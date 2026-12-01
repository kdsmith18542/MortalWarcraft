#include "MortalMastery.h"
#include "MortalAttributes.h"
#include "MortalCombatSkills.h"
#include "MortalLevel.h"
#include "MortalStats.h"
#include "Chat.h"
#include "WorldSession.h"
#include <unordered_map>

struct MasteryProgress
{
    bool starterApplied = false;
    uint32 attrPool = 0;
    uint32 lastLevelRewarded = 1;
    uint32 invested[MASTERY_TREE_COUNT] = { 0, 0, 0 };
};

static std::unordered_map<uint32, MasteryProgress> s_progress;

static MasteryProgress& GetProgress(Player* player)
{
    return s_progress[player->GetGUID().GetCounter()];
}

void MortalMastery::Load()
{
    LOG_INFO("module", ">> mod-mortal: MortalMastery system loaded");
    LOG_INFO("module", ">> mod-mortal: Mastery replaces talents ({} trees, {} points max, {} skill pts per point)",
        MASTERY_TREE_COUNT, MAX_MASTERY_POINTS, SKILL_POINTS_PER_MASTERY);
}

void MortalMastery::Unload()
{
    s_progress.clear();
}

void MortalMastery::OnLogin(Player* player)
{
    LoadProgress(player);
    EnsureActives(player);
}

static uint32 TreeActiveSpell(uint32 tree)
{
    switch (tree)
    {
        case MASTERY_WARLORD:  return 12975; // Rallying Cry (Last Stand base)
        case MASTERY_GUARDIAN: return 22812; // Bulwark Stance (Barkskin base)
        case MASTERY_EXPLORER: return 2983;  // Pathfinder's Step (Sprint base)
        default:                return 0;
    }
}

void MortalMastery::EnsureActives(Player* player)
{
    MasteryProgress& p = GetProgress(player);
    for (uint32 tree = 0; tree < MASTERY_TREE_COUNT; ++tree)
    {
        uint32 spellId = TreeActiveSpell(tree);
        if (!spellId)
            continue;

        if (p.invested[tree] > 0)
        {
            if (!player->HasSpell(spellId))
                player->learnSpell(spellId, false);
        }
        else if (player->HasSpell(spellId))
            player->removeSpell(spellId, SPEC_MASK_ALL, false);
    }
}

void MortalMastery::OnLogout(Player* player)
{
    s_progress.erase(player->GetGUID().GetCounter());
}

uint32 MortalMastery::GetEarnedPoints(Player* player)
{
    uint32 total = MortalLevel::GetTotalSkillPoints(player);
    uint32 earned = total / SKILL_POINTS_PER_MASTERY;
    return std::min(earned, uint32(MAX_MASTERY_POINTS));
}

uint32 MortalMastery::GetInvested(Player* player, uint32 tree)
{
    if (tree >= MASTERY_TREE_COUNT)
        return 0;
    return GetProgress(player).invested[tree];
}

uint32 MortalMastery::GetAvailable(Player* player)
{
    uint32 earned = GetEarnedPoints(player);
    uint32 spent = 0;
    for (uint32 t = 0; t < MASTERY_TREE_COUNT; ++t)
        spent += GetInvested(player, t);
    return earned > spent ? earned - spent : 0;
}

bool MortalMastery::Invest(Player* player, uint32 tree)
{
    if (tree >= MASTERY_TREE_COUNT)
        return false;

    if (GetAvailable(player) == 0)
    {
        ChatHandler(player->GetSession()).SendSysMessage("No mastery points available. Earn skill points through use (50 skill points = 1 mastery point).");
        return false;
    }

    uint32 stat = TreeSignatureStat(tree);
    if (!MortalAttributes::CanIncreaseAttribute(player, stat, MASTERY_ATTRIBUTE_GIFT))
    {
        ChatHandler(player->GetSession()).SendSysMessage("That tree's gift would exceed your attribute caps. Raise other stats later or invest in a different tree.");
        return false;
    }

    GetProgress(player).invested[tree]++;
    MortalAttributes::ModifyAttributePoints(player, stat, MASTERY_ATTRIBUTE_GIFT);
    MortalStats::Apply(player);
    EnsureActives(player);
    SaveProgress(player);

    std::string msg = std::string("Mastery invested: ") + TreeName(tree) + " (+" +
        std::to_string(MASTERY_ATTRIBUTE_GIFT) + " " +
        (stat == 0 ? "Strength" : stat == 1 ? "Agility" : stat == 2 ? "Stamina" : stat == 3 ? "Intellect" : "Spirit") + ").";
    ChatHandler(player->GetSession()).SendSysMessage(msg);
    return true;
}

void MortalMastery::GrantTestPoint(Player* player, uint32 tree)
{
    if (tree >= MASTERY_TREE_COUNT)
        return;

    uint32 stat = TreeSignatureStat(tree);
    if (!MortalAttributes::CanIncreaseAttribute(player, stat, MASTERY_ATTRIBUTE_GIFT))
    {
        ChatHandler(player->GetSession()).SendSysMessage("Attribute caps prevent this test point.");
        return;
    }

    GetProgress(player).invested[tree]++;
    MortalAttributes::ModifyAttributePoints(player, stat, MASTERY_ATTRIBUTE_GIFT);
    MortalStats::Apply(player);
    EnsureActives(player);
    SaveProgress(player);
}

void MortalMastery::Respec(Player* player)
{
    MasteryProgress& p = GetProgress(player);
    uint32 refunded = 0;

    for (uint32 tree = 0; tree < MASTERY_TREE_COUNT; ++tree)
    {
        uint32 invested = p.invested[tree];
        if (!invested)
            continue;

        uint32 stat = TreeSignatureStat(tree);
        uint32 gift = invested * MASTERY_ATTRIBUTE_GIFT;
        uint32 current = MortalAttributes::GetAttributePoints(player, stat);
        MortalAttributes::SetAttributePoints(player, stat, current > gift ? current - gift : 0);
        p.invested[tree] = 0;
        refunded += invested;
    }

    SaveProgress(player);
    MortalStats::Apply(player);
    EnsureActives(player);
    ChatHandler(player->GetSession()).SendSysMessage("Mastery reset: " +
        std::to_string(refunded) + " points refunded.");
}

uint32 MortalMastery::GetAttrPool(Player* player)
{
    return GetProgress(player).attrPool;
}

void MortalMastery::GrantPool(Player* player, uint32 amount)
{
    if (amount == 0)
        return;
    GetProgress(player).attrPool += amount;
    SaveProgress(player);
}

bool MortalMastery::SpendPool(Player* player, uint32 statType, uint32 amount)
{
    if (statType > 4 || amount == 0)
        return false;

    MasteryProgress& p = GetProgress(player);
    if (p.attrPool < amount)
    {
        ChatHandler(player->GetSession()).SendSysMessage("Not enough unspent attribute points. Level your skills to earn more.");
        return false;
    }

    if (!MortalAttributes::CanIncreaseAttribute(player, statType, amount))
    {
        ChatHandler(player->GetSession()).SendSysMessage("That would exceed your attribute caps (150 per stat, 400 total).");
        return false;
    }

    p.attrPool -= amount;
    MortalAttributes::ModifyAttributePoints(player, statType, amount);
    MortalStats::Apply(player);
    SaveProgress(player);
    return true;
}

bool MortalMastery::HasStarter(Player* player)
{
    return GetProgress(player).starterApplied;
}

void MortalMastery::MarkStarter(Player* player, uint32 poolGrant)
{
    MasteryProgress& p = GetProgress(player);
    p.starterApplied = true;
    p.attrPool += poolGrant;
    p.lastLevelRewarded = 1;
    SaveProgress(player);
}

void MortalMastery::OnDerivedLevelUp(Player* player, uint32 oldLevel, uint32 newLevel)
{
    if (newLevel <= oldLevel)
        return;

    MasteryProgress& p = GetProgress(player);
    uint32 from = std::max(oldLevel, p.lastLevelRewarded);
    if (newLevel <= from)
        return;

    uint32 grant = (newLevel - from) * ATTR_POOL_PER_LEVEL;
    p.lastLevelRewarded = newLevel;
    p.attrPool += grant;
    SaveProgress(player);

    ChatHandler(player->GetSession()).SendSysMessage("Derived level " + std::to_string(newLevel) +
        ": +" + std::to_string(grant) + " attribute points. Spend them in the Mortal character panel.");
}

void MortalMastery::SendSummary(Player* player)
{
    ChatHandler chat(player->GetSession());
    chat.SendSysMessage("Mortal advancement: " + std::to_string(GetAvailable(player)) + " mastery available (" +
        std::to_string(GetInvested(player, MASTERY_WARLORD)) + " Warlord / " +
        std::to_string(GetInvested(player, MASTERY_GUARDIAN)) + " Guardian / " +
        std::to_string(GetInvested(player, MASTERY_EXPLORER)) + " Explorer), " +
        std::to_string(GetAttrPool(player)) + " attribute points unspent.");
}

char const* MortalMastery::TreeName(uint32 tree)
{
    switch (tree)
    {
        case MASTERY_WARLORD:  return "Warlord";
        case MASTERY_GUARDIAN: return "Guardian";
        case MASTERY_EXPLORER: return "Explorer";
        default:                return "Unknown";
    }
}

uint32 MortalMastery::TreeSignatureStat(uint32 tree)
{
    switch (tree)
    {
        case MASTERY_WARLORD:  return 0; // Strength
        case MASTERY_GUARDIAN: return 2; // Stamina
        case MASTERY_EXPLORER: return 1; // Agility
        default:                return 4;
    }
}

void MortalMastery::LoadProgress(Player* player)
{
    uint32 guid = player->GetGUID().GetCounter();
    MasteryProgress& p = s_progress[guid];

    CharacterDatabasePreparedStatement* stmt = CharacterDatabase.GetPreparedStatement(CHAR_SEL_MORTAL_PROGRESS);
    stmt->SetData(0, guid);
    PreparedQueryResult result = CharacterDatabase.Query(stmt);
    if (result)
    {
        Field* fields = result->Fetch();
        p.starterApplied = fields[0].Get<uint8>() != 0;
        p.attrPool = fields[1].Get<uint32>();
        p.lastLevelRewarded = std::max<uint32>(fields[2].Get<uint8>(), 1);
        p.invested[MASTERY_WARLORD] = fields[3].Get<uint8>();
        p.invested[MASTERY_GUARDIAN] = fields[4].Get<uint8>();
        p.invested[MASTERY_EXPLORER] = fields[5].Get<uint8>();
    }
}

void MortalMastery::SaveProgress(Player* player)
{
    uint32 guid = player->GetGUID().GetCounter();
    MasteryProgress& p = s_progress[guid];

    CharacterDatabasePreparedStatement* stmt = CharacterDatabase.GetPreparedStatement(CHAR_REP_MORTAL_PROGRESS);
    stmt->SetData(0, guid);
    stmt->SetData(1, p.starterApplied ? 1 : 0);
    stmt->SetData(2, p.attrPool);
    stmt->SetData(3, p.lastLevelRewarded);
    stmt->SetData(4, p.invested[MASTERY_WARLORD]);
    stmt->SetData(5, p.invested[MASTERY_GUARDIAN]);
    stmt->SetData(6, p.invested[MASTERY_EXPLORER]);
    CharacterDatabase.Execute(stmt);
}

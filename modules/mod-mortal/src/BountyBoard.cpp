#include "BountyBoard.h"
#include "Player.h"
#include "DatabaseEnv.h"
#include "WorldSession.h"
#include "Chat.h"
#include "StringConvert.h"
#include <algorithm>
#include <limits>

void BountyBoard::Load() { LOG_INFO("module", ">> mod-mortal: BountyBoard system loaded"); LoadBounties(); }
void BountyBoard::Unload() {}

void BountyBoard::OnPlayerKill(Player* killer, Player* victim)
{
    uint32 amount = GetBountyOnPlayer(victim);
    if (amount == 0) return;
    // amount * GOLD overflows uint32 past 429,496 gold; ModifyMoney takes int32, so clamp in 64-bit first.
    int64 copper = static_cast<int64>(amount) * GOLD;
    killer->ModifyMoney(static_cast<int32>(std::min<int64>(copper, std::numeric_limits<int32>::max())));
    ChatHandler(killer->GetSession()).PSendSysMessage("You claimed a bounty of %u gold!", amount);
    CharacterDatabasePreparedStatement* stmt = CharacterDatabase.GetPreparedStatement(CHAR_DEL_MORTAL_BOUNTIES_ON_TARGET);
    stmt->SetData(0, victim->GetGUID().GetCounter());
    CharacterDatabase.Execute(stmt);
}

bool BountyBoard::PostBounty(Player* poster, Player* target, uint32 amount)
{
    // 64-bit cost: a uint32 amount * GOLD wraps and would let a huge bounty cost almost nothing.
    uint64 cost = static_cast<uint64>(amount) * GOLD;
    if (poster->GetMoney() < cost)
        { ChatHandler(poster->GetSession()).SendSysMessage("You don't have enough gold."); return false; }
    poster->ModifyMoney(-static_cast<int32>(cost)); // cost <= GetMoney() <= MAX_MONEY_AMOUNT, so it fits
    CharacterDatabasePreparedStatement* stmt = CharacterDatabase.GetPreparedStatement(CHAR_INS_MORTAL_BOUNTY);
    stmt->SetData(0, poster->GetGUID().GetCounter()); stmt->SetData(1, target->GetGUID().GetCounter());
    stmt->SetData(2, amount); stmt->SetData(3, time(nullptr));
    CharacterDatabase.Execute(stmt);
    ChatHandler(poster->GetSession()).PSendSysMessage("Bounty of %u gold placed on %s!", amount, target->GetName().c_str());
    return true;
}

bool BountyBoard::ClaimBounty(Player* claimer, Player* target) { return IsPlayerBountied(target); }

uint32 BountyBoard::GetBountyOnPlayer(Player* target)
{
    CharacterDatabasePreparedStatement* stmt = CharacterDatabase.GetPreparedStatement(CHAR_SEL_MORTAL_BOUNTY);
    stmt->SetData(0, target->GetGUID().GetCounter());
    PreparedQueryResult result = CharacterDatabase.Query(stmt);
    if (!result)
        return 0;
    // COALESCE(SUM(..)) is a DECIMAL: Field::Get<uint32>() would read its text buffer ("0") as a raw
    // integer and return garbage, so every player looked bountied. Read the text and parse it.
    uint64 total = Acore::StringTo<uint64>(result->Fetch()[0].Get<std::string>()).value_or(0);
    return total > std::numeric_limits<uint32>::max() ? std::numeric_limits<uint32>::max()
                                                       : static_cast<uint32>(total);
}

bool BountyBoard::IsPlayerBountied(Player* target) { return GetBountyOnPlayer(target) > 0; }
void BountyBoard::LoadBounties() {}

-- Mortal Warcraft - World Database Tables
CREATE TABLE IF NOT EXISTS `zones_risk_flags` (
    `zone_id` INT UNSIGNED NOT NULL PRIMARY KEY,
    `risk_tier` TINYINT UNSIGNED NOT NULL DEFAULT 0 COMMENT '0=Green, 1=Yellow, 2=Red',
    `description` VARCHAR(128) DEFAULT NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8;

DELETE FROM `zones_risk_flags`;
REPLACE INTO `zones_risk_flags` VALUES
(1,0,'Dun Morogh - Safe starting zone'),
(3,1,'Badlands - Mid-risk zone'),
(4,2,'Blasted Lands - High-risk zone (Kazzak world boss)'),
(8,1,'Swamp of Sorrows - Mid-risk zone'),
(10,1,'Duskwood - Mixed risk, dark theme'),
(11,1,'Wetlands - Mid-risk zone'),
(12,0,'Elwynn Forest - Safe starting zone'),
(14,0,'Durotar - Safe starting zone'),
(16,1,'Azshara - Mid-risk zone (Azuregos world boss)'),
(17,1,'The Barrens - Mid-risk zone'),
(28,1,'Western Plaguelands - Mixed risk'),
(33,2,'Stranglethorn Vale - Full-loot PvP zone'),
(36,1,'Alterac Mountains - Mid-risk zone'),
(38,0,'Loch Modan - Safe zone'),
(40,1,'Westfall - Mid-risk farming zone'),
(41,2,'Deadwind Pass - High-risk zone'),
(44,1,'Redridge Mountains - Mid-risk PvP zone'),
(45,1,'Arathi Highlands - Mid-risk PvP zone'),
(46,2,'Burning Steppes - High-risk zone'),
(47,1,'Hinterlands - Mid-risk zone'),
(51,1,'Searing Gorge - Mid-risk zone'),
(65,1,'Dragonblight - Mid-risk zone'),
(66,1,'Zul''Drak - Mid-risk zone'),
(67,1,'The Storm Peaks - Mixed risk'),
(85,0,'Tirisfal Glades - Safe starting zone'),
(130,1,'Silverpine Forest - Mid-risk zone'),
(139,2,'Eastern Plaguelands - High-risk zone'),
(141,0,'Teldrassil - Safe starting zone'),
(148,1,'Darkshore - Mid-risk zone'),
(210,2,'Icecrown - High-risk zone (ICC raid)'),
(215,0,'Mulgore - Safe starting zone'),
(267,1,'Hillsbrad Foothills - Mid-risk zone'),
(331,1,'Ashenvale - Mid-risk PvP zone'),
(357,1,'Feralas - Mid-risk zone'),
(361,1,'Felwood - Mid-risk zone'),
(394,1,'Grizzly Hills - Mid-risk zone'),
(400,1,'Thousand Needles - Mid-risk zone'),
(405,1,'Desolace - Mid-risk zone'),
(406,1,'Stonetalon Mountains - Mid-risk zone'),
(440,1,'Tanaris - Mid-risk zone'),
(490,1,'Un''Goro Crater - Mid-risk zone'),
(495,1,'Howling Fjord - Mid-risk zone'),
(618,1,'Winterspring - Mid-risk zone'),
(1377,2,'Silithus - High-risk zone (AQ raid)'),
(1497,0,'Undercity - Safe capital'),
(1519,0,'Stormwind - Safe capital'),
(1537,0,'Ironforge - Safe capital'),
(1637,0,'Orgrimmar - Safe capital'),
(1638,0,'Thunder Bluff - Safe capital'),
(1657,0,'Darnassus - Safe capital'),
(2817,0,'Crystalsong Forest - Safe zone (Dalaran)'),
(3430,0,'Eversong Woods - Safe starting zone'),
(3433,1,'Ghostlands - Mid-risk zone'),
(3483,1,'Hellfire Peninsula - Mid-risk zone'),
(3487,0,'Silvermoon City - Safe capital'),
(3518,1,'Nagrand - Mid-risk zone'),
(3519,1,'Terokkar Forest - Mid-risk zone'),
(3520,2,'Shadowmoon Valley - High-risk zone (Doomwalker world boss)'),
(3521,1,'Zangarmarsh - Mid-risk zone'),
(3522,1,'Blade''s Edge Mountains - Mid-risk zone'),
(3523,1,'Netherstorm - Mid-risk zone'),
(3524,0,'Azuremyst Isle - Safe starting zone'),
(3525,1,'Bloodmyst Isle - Mid-risk zone'),
(3537,1,'Borean Tundra - Mid-risk zone'),
(3557,0,'The Exodar - Safe capital'),
(3703,0,'Shattrath City - Safe capital'),
(3711,1,'Sholazar Basin - Mid-risk zone'),
(4080,1,'Isle of Quel''Danas - Red pocket at the Sunwell'),
(4197,2,'Wintergrasp - World PvP zone (siege warfare)'),
(4395,0,'Dalaran - Safe capital'),
(4742,1,'Hrothgar''s Landing - Mid-risk zone');



-- Red-zone full-loot corpse chest (dynamic loot added at runtime)
DELETE FROM `gameobject_template` WHERE `entry` = 500000;
CREATE TEMPORARY TABLE `tmp_mortal_corpse_chest` AS SELECT * FROM `gameobject_template` WHERE `entry` = 32 LIMIT 1;
UPDATE `tmp_mortal_corpse_chest` SET `entry` = 500000, `name` = 'Corpse Chest', `displayId` = 10, `Data0` = 0, `Data1` = 0, `Data2` = 0, `ScriptName` = 'MortalLogScript';
INSERT INTO `gameobject_template` SELECT * FROM `tmp_mortal_corpse_chest`;
DROP TEMPORARY TABLE `tmp_mortal_corpse_chest`;

CREATE TABLE IF NOT EXISTS `mortal_workstations` (
    `gameobject_entry` INT UNSIGNED NOT NULL PRIMARY KEY,
    `workstation_type` TINYINT UNSIGNED NOT NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8;

REPLACE INTO `mortal_workstations` VALUES (100,1),(101,2),(102,3),(103,4),(104,5);

CREATE TABLE IF NOT EXISTS `mortal_task_board_templates` (
    `id` INT UNSIGNED NOT NULL AUTO_INCREMENT PRIMARY KEY, `type` TINYINT UNSIGNED NOT NULL DEFAULT 0,
    `target_entry` INT UNSIGNED NOT NULL DEFAULT 0, `target_count` INT UNSIGNED NOT NULL DEFAULT 1,
    `reward_gold` INT UNSIGNED NOT NULL DEFAULT 0, `reward_item_id` MEDIUMINT UNSIGNED NOT NULL DEFAULT 0,
    `reward_item_count` INT UNSIGNED NOT NULL DEFAULT 0, `min_level` TINYINT UNSIGNED NOT NULL DEFAULT 1,
    `max_level` TINYINT UNSIGNED NOT NULL DEFAULT 25, `cooldown_ms` INT UNSIGNED NOT NULL DEFAULT 86400000
) ENGINE=InnoDB DEFAULT CHARSET=utf8;

CREATE TABLE IF NOT EXISTS `mortal_ecosystem_spawn_weights` (
    `zone_id` INT UNSIGNED NOT NULL, `creature_entry` INT UNSIGNED NOT NULL,
    `base_weight` FLOAT NOT NULL DEFAULT 1.0, `current_weight` FLOAT NOT NULL DEFAULT 1.0,
    `min_weight` FLOAT NOT NULL DEFAULT 0.1, `max_weight` FLOAT NOT NULL DEFAULT 3.0,
    `last_adjustment` INT UNSIGNED NOT NULL DEFAULT 0,
    PRIMARY KEY (`zone_id`, `creature_entry`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8;

CREATE TABLE IF NOT EXISTS `mortal_contract_templates` (
    `id` INT UNSIGNED NOT NULL AUTO_INCREMENT PRIMARY KEY, `type` TINYINT UNSIGNED NOT NULL,
    `target_entry` INT UNSIGNED NOT NULL DEFAULT 0, `target_count` INT UNSIGNED NOT NULL DEFAULT 1,
    `duration` INT UNSIGNED NOT NULL DEFAULT 3600, `base_reward` INT UNSIGNED NOT NULL DEFAULT 0,
    `penalty` INT UNSIGNED NOT NULL DEFAULT 0, `min_level` TINYINT UNSIGNED NOT NULL DEFAULT 1
) ENGINE=InnoDB DEFAULT CHARSET=utf8;

CREATE TABLE IF NOT EXISTS `mortal_caravan_routes` (
    `id` INT UNSIGNED NOT NULL AUTO_INCREMENT PRIMARY KEY, `start_zone` INT UNSIGNED NOT NULL,
    `end_zone` INT UNSIGNED NOT NULL, `duration` INT UNSIGNED NOT NULL DEFAULT 300,
    `reward_gold` INT UNSIGNED NOT NULL DEFAULT 50, `risk_tier` TINYINT UNSIGNED NOT NULL DEFAULT 0
) ENGINE=InnoDB DEFAULT CHARSET=utf8;

REPLACE INTO `mortal_caravan_routes` VALUES (1,1,3,300,50,0),(2,3,1,300,50,1),(3,1519,3,600,100,2);

CREATE TABLE IF NOT EXISTS `mortal_stronghold_locations` (
    `id` INT UNSIGNED NOT NULL AUTO_INCREMENT PRIMARY KEY, `zone_id` INT UNSIGNED NOT NULL,
    `name` VARCHAR(64) NOT NULL, `pos_x` FLOAT NOT NULL, `pos_y` FLOAT NOT NULL,
    `pos_z` FLOAT NOT NULL, `map_id` INT UNSIGNED NOT NULL DEFAULT 0
) ENGINE=InnoDB DEFAULT CHARSET=utf8;

REPLACE INTO `mortal_stronghold_locations` VALUES (1,33,'STV Stronghold',0,0,0,0),(2,1,'Kalimdor Keep',0,0,0,1);

CREATE TABLE IF NOT EXISTS `mortal_titles` (
    `id` INT UNSIGNED NOT NULL AUTO_INCREMENT PRIMARY KEY, `title` VARCHAR(64) NOT NULL,
    `condition_type` TINYINT UNSIGNED NOT NULL DEFAULT 0, `condition_value` INT UNSIGNED NOT NULL DEFAULT 0
) ENGINE=InnoDB DEFAULT CHARSET=utf8;

REPLACE INTO `mortal_titles` VALUES (1,'the Brave',0,100),(2,'the Ruthless',1,1000),(3,'the Merciless',1,5000),(4,'Master Crafter',2,100),(5,'the Explorer',3,50);

CREATE TABLE IF NOT EXISTS `mortal_regional_bank_npcs` (
    `entry` INT UNSIGNED NOT NULL PRIMARY KEY, `zone_id` INT UNSIGNED NOT NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8;

REPLACE INTO `mortal_regional_bank_npcs` VALUES (2500,1),(2501,3),(2502,1519);

-- Lumberjacking: Rough Wood / Wooden Plank (copied from Simple Wood 4470)
DELETE FROM `item_template` WHERE `entry` IN (900000, 900001);
CREATE TEMPORARY TABLE `tmp_mortal_item` AS SELECT * FROM `item_template` WHERE `entry` = 4470 LIMIT 1;
UPDATE `tmp_mortal_item` SET `entry` = 900000, `name` = 'Rough Wood', `displayid` = 21102, `Quality` = 1, `stackable` = 20, `BuyPrice` = 0, `SellPrice` = 5, `description` = 'Rough timber gathered from fallen logs.';
INSERT INTO `item_template` SELECT * FROM `tmp_mortal_item`;
UPDATE `tmp_mortal_item` SET `entry` = 900001, `name` = 'Wooden Plank', `displayid` = 7375, `BuyPrice` = 0, `SellPrice` = 10, `description` = 'A rough plank cut from rough wood.';
INSERT INTO `item_template` SELECT * FROM `tmp_mortal_item`;
DROP TEMPORARY TABLE `tmp_mortal_item`;

-- Fallen Log (lumber node) + loot + starting-zone spawns
DELETE FROM `gameobject_template` WHERE `entry` = 500001;
CREATE TEMPORARY TABLE `tmp_mortal_log` AS SELECT * FROM `gameobject_template` WHERE `entry` = 32 LIMIT 1;
UPDATE `tmp_mortal_log` SET `entry` = 500001, `type` = 3, `displayId` = 10, `name` = 'Fallen Log', `Data0` = 0, `Data1` = 50001, `Data2` = 0;
INSERT INTO `gameobject_template` SELECT * FROM `tmp_mortal_log`;
DROP TEMPORARY TABLE `tmp_mortal_log`;

REPLACE INTO `gameobject_loot_template` (`Entry`, `Item`, `Reference`, `Chance`, `QuestRequired`, `LootMode`, `GroupId`, `MinCount`, `MaxCount`, `Comment`)
VALUES (50001, 900000, 0, 100, 0, 1, 0, 1, 3, 'Fallen Log - Rough Wood');

DELETE FROM `gameobject` WHERE `id` = 500001;
INSERT INTO `gameobject` (`id`, `map`, `zoneId`, `areaId`, `spawnMask`, `phaseMask`, `position_x`, `position_y`, `position_z`, `orientation`, `rotation0`, `rotation1`, `rotation2`, `rotation3`, `spawntimesecs`, `animprogress`, `state`, `ScriptName`, `VerifiedBuild`) VALUES
(500001, 0, 12, 0, 1, 1, -8925, -150, 83.5, 0, 0, 0, 0, 0, 120, 100, 1, '', 0),
(500001, 1, 14, 0, 1, 1, -640, -4240, 38.7, 0, 0, 0, 0, 0, 120, 100, 1, '', 0),
(500001, 530, 3526, 0, 1, 1, -3940, -13910, 100.6, 0, 0, 0, 0, 0, 120, 100, 1, '', 0);

-- Classless spell books (teach rank-1 vanilla spells via MortalBookScript)
DELETE FROM `item_template` WHERE `entry` BETWEEN 900010 AND 900013;
CREATE TEMPORARY TABLE `tmp_mortal_book` AS SELECT * FROM `item_template` WHERE `entry` = 973 LIMIT 1;
UPDATE `tmp_mortal_book` SET `entry` = 900010, `name` = 'Tome of Fireball', `displayid` = 1103, `Quality` = 1, `AllowableClass` = -1, `AllowableRace` = -1, `spellid_1` = 0, `spelltrigger_1` = 0, `spellcharges_1` = 0, `stackable` = 1, `bonding` = 0, `RequiredLevel` = 0, `ItemLevel` = 1, `BuyPrice` = 0, `SellPrice` = 0, `description` = 'Teaches Fireball (rank 1).', `ScriptName` = 'MortalBookScript';
INSERT INTO `item_template` SELECT * FROM `tmp_mortal_book`;
UPDATE `tmp_mortal_book` SET `entry` = 900011, `name` = 'Tome of Frostbolt', `description` = 'Teaches Frostbolt (rank 1).';
INSERT INTO `item_template` SELECT * FROM `tmp_mortal_book`;
UPDATE `tmp_mortal_book` SET `entry` = 900012, `name` = 'Tome of Shadow Bolt', `description` = 'Teaches Shadow Bolt (rank 1).';
INSERT INTO `item_template` SELECT * FROM `tmp_mortal_book`;
UPDATE `tmp_mortal_book` SET `entry` = 900013, `name` = 'Tome of Healing Touch', `description` = 'Teaches Healing Touch (rank 1).';
INSERT INTO `item_template` SELECT * FROM `tmp_mortal_book`;
DROP TEMPORARY TABLE `tmp_mortal_book`;

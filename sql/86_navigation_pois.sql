-- ==================================================
-- Project Mortal Warcraft
-- Feature: Navigation POI System
-- Description: Point-of-Interest registry for map pins and navigation
-- Based on: docs/specs/39-navigation-and-wayfinding.md
--
-- Apply this file to acore_world. Per-player discovery lives in the
-- character DB: sql/86b_navigation_poi_discovery.sql.
-- ==================================================

-- Map POIs Registry
-- Server-driven POIs for map pins and navigation
CREATE TABLE IF NOT EXISTS `mortal_map_pois` (
    `id` INT UNSIGNED NOT NULL AUTO_INCREMENT PRIMARY KEY,
    `code` VARCHAR(64) NOT NULL UNIQUE COMMENT 'POI_BANK_SW, POI_SHRINE_ELWYNN01',
    `category` VARCHAR(32) NOT NULL COMMENT 'SERVICE, STRONGHOLD, HELLGATE, WARFRONT, SECRET',
    `map_id` INT UNSIGNED NOT NULL,
    `position_x` FLOAT NOT NULL,
    `position_y` FLOAT NOT NULL,
    `position_z` FLOAT NOT NULL,
    `discovery_mode` VARCHAR(16) NOT NULL DEFAULT 'VISITED' COMMENT 'ALWAYS, VISITED, NEVER',
    `zone_id` INT UNSIGNED NOT NULL,
    `wma_id` INT UNSIGNED NULL COMMENT 'WorldMapArea.dbc ID for world->map conversion (e.g. 301 Stormwind)',
    `map_file` VARCHAR(64) NULL COMMENT '3.3.5a map file from GetMapInfo (e.g. Stormwind); sent to the client for pin matching',
    `flags` INT UNSIGNED NOT NULL DEFAULT 0 COMMENT '1=red-zone only, 2=pvp objective',
    `icon_hint` VARCHAR(32) NULL COMMENT 'bank, shrine, stronghold, hellgate',
    `label` VARCHAR(64) NULL COMMENT 'In-game name',
    `notes` VARCHAR(255) NULL,
    INDEX `idx_map` (`map_id`),
    INDEX `idx_zone` (`zone_id`),
    INDEX `idx_category` (`category`),
    INDEX `idx_discovery` (`discovery_mode`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci COMMENT='Map POI registry';

-- Player POI Discovery lives in the character DB:
--   sql/86b_navigation_poi_discovery.sql

-- Seed Data: Core Services (Always Known)
-- Seed Data: Core Services (Always Known).
-- Coordinates are real spawn positions (auctioneers/innkeepers), verified to
-- convert inside the 0..100 map bounds via Map2ZoneCoordinates.
INSERT INTO `mortal_map_pois` (`code`, `category`, `map_id`, `position_x`, `position_y`, `position_z`, `discovery_mode`, `zone_id`, `wma_id`, `map_file`, `icon_hint`, `label`) VALUES
('POI_AH_STORMWIND', 'SERVICE', 0, -8821.53, 659.89, 97.46, 'ALWAYS', 1519, 301, 'Stormwind', 'auction', 'Stormwind Auction House'),
('POI_AH_ORGRIMMAR', 'SERVICE', 1, 1667.62, -4463.76, 20.39, 'ALWAYS', 1637, 321, 'Ogrimmar', 'auction', 'Orgrimmar Auction House'),
('POI_INN_STORMWIND', 'SERVICE', 0, -8867.79, 673.67, 97.99, 'ALWAYS', 1519, 301, 'Stormwind', 'inn', 'Stormwind Inn'),
('POI_INN_ORGRIMMAR', 'SERVICE', 1, 1633.99, -4439.37, 15.76, 'ALWAYS', 1637, 321, 'Ogrimmar', 'inn', 'Orgrimmar Inn')
ON DUPLICATE KEY UPDATE `label` = VALUES(`label`), `wma_id` = VALUES(`wma_id`), `map_file` = VALUES(`map_file`),
  `position_x` = VALUES(`position_x`), `position_y` = VALUES(`position_y`), `position_z` = VALUES(`position_z`),
  `icon_hint` = VALUES(`icon_hint`);


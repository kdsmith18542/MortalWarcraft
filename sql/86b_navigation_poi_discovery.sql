-- ==================================================
-- Project Mortal Warcraft
-- Feature: Navigation POI discovery (character DB)
-- Apply to acore_characters. The registry itself is in the world DB
-- (sql/86_navigation_pois.sql).
-- ==================================================

CREATE TABLE IF NOT EXISTS `mortal_player_poi_discovery` (
    `guid` INT UNSIGNED NOT NULL COMMENT 'characters.guid',
    `poi_id` INT UNSIGNED NOT NULL COMMENT 'mortal_map_pois.id (world DB)',
    `discovered_at` INT UNSIGNED NOT NULL DEFAULT 0,
    PRIMARY KEY (`guid`, `poi_id`),
    INDEX `idx_poi` (`poi_id`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci COMMENT='Player POI discovery tracking';

-- Portal compatibility tables (world side): referenced by the Atlas
-- backend map/market/dashboard endpoints. Idempotent.
CREATE TABLE IF NOT EXISTS `zones` (
    `zone_id` INT UNSIGNED NOT NULL PRIMARY KEY,
    `zone_name` VARCHAR(128) NOT NULL DEFAULT ''
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

CREATE TABLE IF NOT EXISTS `seasonal_pve_events` (
    `event_id` INT UNSIGNED NOT NULL PRIMARY KEY,
    `active` TINYINT(1) NOT NULL DEFAULT 0,
    `end_time` BIGINT NOT NULL DEFAULT 0,
    `zone_list` TEXT
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

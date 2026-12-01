-- Portal compatibility tables: referenced by the Atlas backend but not
-- created by any other migration. All idempotent.
-- Placement: mortal_bounty_board is read beside characters-side tables
-- (character profile bounty lookup), so it lives in the characters DB.
-- zones and seasonal_pve_events are world data: characters DB file splits
-- them out — see the WORLD section below (applied to acore_*_world).

-- CHARACTERS section (apply to acore_mortal_characters):
CREATE TABLE IF NOT EXISTS `mortal_bounty_board` (
    `id` INT UNSIGNED NOT NULL AUTO_INCREMENT PRIMARY KEY,
    `target_name` VARCHAR(64) NOT NULL,
    `bounty_amount` INT UNSIGNED NOT NULL DEFAULT 0,
    `status` VARCHAR(16) NOT NULL DEFAULT 'active',
    INDEX `idx_target` (`target_name`, `status`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;

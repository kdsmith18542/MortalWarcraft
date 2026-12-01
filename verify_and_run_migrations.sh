#!/bin/bash
# Mortal Warcraft Migration Verification and Execution Script
# Canonical schema source: modules/mod-mortal/sql/db_{characters,world}/
# (top-level sql/ contains an older fork with divergent shapes; the module
#  base files win — see docs/specs/30-db-migrations-mortal-core.md)

DB_USER="${DB_USER:-root}"
DB_PASS="${DB_PASS:-${MYSQL_ROOT_PASSWORD:?set MYSQL_ROOT_PASSWORD or DB_PASS}}"
WORLD_DB="${WORLD_DB:-acore_world}"
CHAR_DB="${CHAR_DB:-acore_characters}"
REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
SQL_DIRS=("$REPO_ROOT/sql" "$REPO_ROOT/modules/mod-mortal/sql/db_world" "$REPO_ROOT/modules/mod-mortal/sql/db_characters")

echo "=========================================="
echo "Mortal Warcraft Migration Verification"
echo "=========================================="
echo ""

# Get existing tables (module tables live under mortal_, character_mortal_,
# character_criminal/noroxy, character_regional and zones_risk_flags names)
echo "Checking existing tables..."
WORLD_TABLES=$(mysql -u "$DB_USER" -p"$DB_PASS" "$WORLD_DB" -N -e "SHOW TABLES;" 2>/dev/null | sort)
CHAR_TABLES=$(mysql -u "$DB_USER" -p"$DB_PASS" "$CHAR_DB" -N -e "SHOW TABLES;" 2>/dev/null | sort)

echo "Found $(echo "$WORLD_TABLES" | grep -c .) tables in world database"
echo "Found $(echo "$CHAR_TABLES" | grep -c .) tables in characters database"
echo ""

# Expected critical tables (names + DBs must match the CHAR_/WORLD_ statements
# in azerothcore/src/server/database/Database/Implementation/CharacterDatabase.cpp)
CRITICAL_TABLES=(
    "character_mortal_skills:characters"
    "character_mortal_attributes:characters"
    "character_mortal_progress:characters"
    "character_mortal_survival:characters"
    "character_mortal_tasks:characters"
    "character_regional_bank:characters"
    "character_criminal_flags:characters"
    "character_notoriety:characters"
    "mortal_bounties:characters"
    "mortal_strongholds:characters"
    "mortal_tcp:characters"
    "zones_risk_flags:world"
)

echo "=== Checking Critical Tables ==="
MISSING_COUNT=0
for entry in "${CRITICAL_TABLES[@]}"; do
    table="${entry%%:*}"
    db="${entry##*:}"

    found=0
    if [ "$db" = "world" ]; then
        if echo "$WORLD_TABLES" | grep -qx "$table"; then
            found=1
        fi
    else
        if echo "$CHAR_TABLES" | grep -qx "$table"; then
            found=1
        fi
    fi

    if [ $found -eq 0 ]; then
        echo "  ✗ MISSING: $table (in $db database)"
        MISSING_COUNT=$((MISSING_COUNT + 1))
    else
        echo "  ✓ Found: $table"
    fi
done

echo ""
echo "Missing critical tables: $MISSING_COUNT"
echo ""

# Find SQL files that create module tables
echo "=== Finding SQL Migration Files ==="
SQL_FILES=()
for dir in "${SQL_DIRS[@]}"; do
    while IFS= read -r f; do
        SQL_FILES+=("$f")
    done < <(ls -1 "$dir"/*.sql 2>/dev/null | sort)
done
echo "Found ${#SQL_FILES[@]} SQL files"

# Check which files need to be run
echo ""
echo "=== Files to Check ==="
for file in "${SQL_FILES[@]}"; do
    filename=$(basename "$file")
    # Check if file creates any module tables
    if grep -qE "CREATE TABLE (IF NOT EXISTS )?.*(mortal_|character_mortal_|character_criminal_|character_notoriety|character_regional_|zones_risk_flags)" "$file" 2>/dev/null; then
        echo "  - $filename (creates module tables)"
    fi
done

echo ""
echo "=========================================="
if [ "$MISSING_COUNT" -gt 0 ]; then
    echo "To run missing migrations, apply the module base files manually, e.g.:"
    echo "  mysql -u \"\$DB_USER\" -p\"\$DB_PASS\" \"$CHAR_DB\" < modules/mod-mortal/sql/db_characters/mod_mortal_base.sql"
    echo "  mysql -u \"\$DB_USER\" -p\"\$DB_PASS\" \"$WORLD_DB\" < modules/mod-mortal/sql/db_world/mod_mortal_base.sql"
    echo "Back up first: mysqldump -u \"\$DB_USER\" -p\"\$DB_PASS\" \"$CHAR_DB\" <tables...> > backup.sql"
else
    echo "All critical tables present."
fi
echo "=========================================="

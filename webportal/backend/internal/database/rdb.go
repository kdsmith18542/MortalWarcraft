package database

import (
	"database/sql"
	"regexp"
	"strings"
)

// Tables that live in the characters database. Everything else is resolved
// against the default (world) database on the same MySQL server. Queries
// stay unqualified in handler code; RDB rewrites them on the way through.
var charsTables = []string{
	"characters",
	"character_notoriety",
	"character_criminal_flags",
	"character_mortal_skills",
	"guild",
	"guild_member",
	"mortal_bounty_board",
	"territory_control_points",
	"pvp_killboard",
	"pvp_killboard_participants",
	"pvp_killboard_loot",
}

var qualifyRe *regexp.Regexp

func init() {
	names := make([]string, len(charsTables))
	copy(names, charsTables)
	// Longest first so guild_member wins over guild.
	for i := 0; i < len(names); i++ {
		for j := i + 1; j < len(names); j++ {
			if len(names[j]) > len(names[i]) {
				names[i], names[j] = names[j], names[i]
			}
		}
	}
	qualifyRe = regexp.MustCompile("(?i)\\b(FROM|JOIN|UPDATE|INTO)(\\s+`?)(" + strings.Join(names, "|") + ")(`?\\b)")
}

// RDB is a drop-in *sql.DB that qualifies characters-side tables with the
// characters database name. The connection's default database is the world
// database, so world tables stay unqualified.
type RDB struct {
	*sql.DB
	charsDB string
}

func Wrap(db *sql.DB, charsDB string) *RDB {
	return &RDB{DB: db, charsDB: charsDB}
}

func (r *RDB) rewrite(query string) string {
	if r.charsDB == "" {
		return query
	}
	return qualifyRe.ReplaceAllString(query, "${1}${2}"+r.charsDB+".${3}${4}")
}

func (r *RDB) Query(query string, args ...any) (*sql.Rows, error) {
	return r.DB.Query(r.rewrite(query), args...)
}

func (r *RDB) QueryRow(query string, args ...any) *sql.Row {
	return r.DB.QueryRow(r.rewrite(query), args...)
}

func (r *RDB) Exec(query string, args ...any) (sql.Result, error) {
	return r.DB.Exec(r.rewrite(query), args...)
}

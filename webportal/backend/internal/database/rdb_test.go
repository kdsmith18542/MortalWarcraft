package database

import (
	"database/sql"
	"testing"
)

func wrapForTest() *RDB {
	return Wrap(&sql.DB{}, "acore_mortal_characters")
}

func TestRewriteQualifiesCharsTables(t *testing.T) {
	r := wrapForTest()
	got := r.rewrite("SELECT guid FROM characters WHERE name = ?")
	want := "SELECT guid FROM acore_mortal_characters.characters WHERE name = ?"
	if got != want {
		t.Fatalf("got %q want %q", got, want)
	}
}

func TestRewriteJoinAndLongestFirst(t *testing.T) {
	r := wrapForTest()
	got := r.rewrite("SELECT * FROM characters c LEFT JOIN guild_member gm ON c.guid = gm.guid LEFT JOIN guild g ON gm.guildid = g.guildid")
	want := "SELECT * FROM acore_mortal_characters.characters c LEFT JOIN acore_mortal_characters.guild_member gm ON c.guid = gm.guid LEFT JOIN acore_mortal_characters.guild g ON gm.guildid = g.guildid"
	if got != want {
		t.Fatalf("got %q want %q", got, want)
	}
}

func TestRewriteLeavesWorldTables(t *testing.T) {
	r := wrapForTest()
	q := "SELECT entry FROM item_template WHERE entry = ?"
	if got := r.rewrite(q); got != q {
		t.Fatalf("world table rewritten: %q", got)
	}
	// guild_sieges starts with guild_ but is a different table; must not match guild.
	q2 := "SELECT * FROM guild_sieges WHERE id = ?"
	if got := r.rewrite(q2); got != q2 {
		t.Fatalf("guild_sieges rewritten: %q", got)
	}
}

func TestRewriteBackticksAndNewlines(t *testing.T) {
	r := wrapForTest()
	got := r.rewrite("SELECT *\nFROM `characters` c\nJOIN `guild` g ON 1=1")
	want := "SELECT *\nFROM `acore_mortal_characters.characters` c\nJOIN `acore_mortal_characters.guild` g ON 1=1"
	if got != want {
		t.Fatalf("got %q want %q", got, want)
	}
}

func TestRewriteEmptyCharsDBIsNoop(t *testing.T) {
	r := Wrap(&sql.DB{}, "")
	q := "SELECT * FROM characters JOIN guild ON 1=1"
	if got := r.rewrite(q); got != q {
		t.Fatalf("expected no-op, got %q", got)
	}
}

func TestRewriteExecTables(t *testing.T) {
	r := wrapForTest()
	got := r.rewrite("INSERT INTO atlas_users (email) VALUES (?)")
	want := "INSERT INTO atlas_users (email) VALUES (?)"
	if got != want {
		t.Fatalf("atlas_users should stay unqualified: %q", got)
	}
	got = r.rewrite("UPDATE characters SET name = ? WHERE guid = ?")
	want = "UPDATE acore_mortal_characters.characters SET name = ? WHERE guid = ?"
	if got != want {
		t.Fatalf("got %q want %q", got, want)
	}
}

func TestRewriteTerritoryReadsChars(t *testing.T) {
	r := wrapForTest()
	got := r.rewrite("SELECT * FROM territory_control_points WHERE zone_id = ?")
	want := "SELECT * FROM acore_mortal_characters.territory_control_points WHERE zone_id = ?"
	if got != want {
		t.Fatalf("got %q want %q", got, want)
	}
}

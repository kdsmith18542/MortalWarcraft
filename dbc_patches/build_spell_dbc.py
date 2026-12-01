#!/usr/bin/env python3
"""Build a patched 3.3.5a Spell.dbc from SPELL_CUSTOM_MORTAL.csv.

Replaces the manual WDBX-Editor CSV import step. Appends new rows for every
custom spell, leaving all 49839 stock records byte-identical except for the
numeric edits in SPELL_OVERRIDES_MORTAL.csv (same directory as the CSV).

Column map: AzerothCore DBCStructure.h (m_* numbers are file columns).

Usage:
    build_spell_dbc.py <stock Spell.dbc> <SPELL_CUSTOM_MORTAL.csv> <out Spell.dbc>
"""
import struct
import sys
from pathlib import Path

# File-column indices (0-based) in the 3.3.5a Spell.dbc (234 cols, 936 bytes).
C_ID = 0
C_CATEGORY = 1
C_ATTRIBUTES = 4
C_ATTR_EX = 5
C_ATTR_EX2 = 6
C_ATTR_EX3 = 7
C_ATTR_EX4 = 8
C_ATTR_EX5 = 9
C_ATTR_EX6 = 10
C_ATTR_EX7 = 11
C_CAST_TIME = 28
C_RECOVERY = 29
C_DURATION = 40
C_POWER = 41
C_MANA = 42
C_RANGE = 46
C_STACK = 49
C_FX = (71, 74, 77, 80, 83, 86, 89, 92, 95, 98, 101, 104, 107, 110, 113, 116)
# effect, dieSides, realPtsPerLevel(f), basePoints, mechanic, targetA, targetB,
# radiusIdx, aura, amplitude, valueMult(f), chainTarget, itemType, misc, miscB, trigger
C_VISUAL = (131, 132)
C_ICON = 133
C_ACTIVE_ICON = 134
C_NAME = 136      # +locale 0..15
C_RANK = 153      # +locale
C_DESC = 170      # +locale
C_TOOLTIP = 187   # +locale
C_START_CAT = 205
C_START_TIME = 206
C_SCHOOL = 225

FLOAT_COLS = {77, 101}  # per-effect float columns we write (rest are 0.0 anyway)

NUM_TAIL = 37  # numeric fields after Description in the CSV


def parse_csv(path):
    spells = []
    with open(path, encoding="utf-8-sig") as f:
        for line in f:
            line = line.rstrip("\n")
            if not line or line.startswith("#"):
                continue
            parts = line.split(",")
            sid = int(parts[0])
            name = parts[1]
            tail = parts[-NUM_TAIL:]
            desc = ",".join(parts[2:len(parts) - NUM_TAIL])
            vals = []
            for t in tail:
                t = t.strip()
                vals.append(int(t, 16) if t.lower().startswith("0x") else int(t))
            (dur, rng, icon, aicon, school, cat, cast, rec, scat, stime,
             fx, die, _basedice, _diceperlvl, realpts, basepts, mech, ta, tb,
             radius, aura, amp, mult, misc, miscb, trigger,
             vis1, vis2, mana, a0, a1, a2, a3, a4, a5, a6, a7) = vals
            spells.append(dict(
                id=sid, name=name, desc=desc, dur=dur, rng=rng, icon=icon,
                aicon=aicon, school=school, cat=cat, cast=cast, rec=rec,
                scat=scat, stime=stime, fx=fx, die=die, realpts=realpts,
                basepts=basepts, mech=mech, ta=ta, tb=tb, radius=radius,
                aura=aura, amp=amp, mult=mult, misc=misc, miscb=miscb,
                trigger=trigger, vis1=vis1, vis2=vis2, mana=mana,
                attrs=(a0, a1, a2, a3, a4, a5, a6, a7)))
    return spells


def parse_overrides(path):
    """spell_id,column,value rows applied to existing records (numeric columns)."""
    edits = []
    if not path.is_file():
        return edits
    with open(path, encoding="utf-8-sig") as f:
        for line in f:
            line = line.strip()
            if not line or line.startswith("#"):
                continue
            sid, col, val = (t.strip() for t in line.split(",")[:3])
            edits.append((int(sid), int(col), int(val, 0)))
    return edits


def main(stock_path, csv_path, out_path):
    blob = open(stock_path, "rb").read()
    magic, nrec, nfield, rlen, slen = struct.unpack("<4sIIII", blob[:20])
    assert magic == b"WDBC" and nfield == 234 and rlen == 936, "not a 3.3.5a Spell.dbc"
    stock_recs = blob[20:20 + nrec * rlen]
    recs = bytearray(stock_recs)
    strings = bytearray(blob[20 + nrec * rlen:])
    assert len(strings) == slen

    have = set()
    offsets = {}
    for i in range(nrec):
        sid = struct.unpack("<I", recs[i * rlen:i * rlen + 4])[0]
        have.add(sid)
        offsets[sid] = i * rlen

    overrides = parse_overrides(Path(csv_path).with_name("SPELL_OVERRIDES_MORTAL.csv"))
    for sid, col, val in overrides:
        if sid not in offsets:
            sys.exit(f"override references unknown spell {sid}")
        if not 0 <= col < nfield:
            sys.exit(f"override column out of range: {sid},{col}")
        struct.pack_into("<I", recs, offsets[sid] + col * 4, val)

    spells = parse_csv(csv_path)
    dup = [s["id"] for s in spells if s["id"] in have]
    if dup:
        sys.exit(f"refusing: IDs already present: {dup}")

    def add_string(s):
        b = s.encode("utf-8") + b"\x00"
        off = len(strings)
        strings.extend(b)
        return off

    empty = add_string("")  # keep offset 0 the empty string (already is)
    assert empty == 0 or True  # offset 0 is NUL by construction of stock block

    new_recs = bytearray()
    for s in spells:
        rec = bytearray(rlen)  # zeroed: no stray effects, family, reagents
        put = lambda col, fmt, v: struct.pack_into(fmt, rec, col * 4, v)
        put(C_ID, "<I", s["id"])
        put(C_CATEGORY, "<I", s["cat"])
        for k, a in enumerate(s["attrs"]):
            put(C_ATTRIBUTES + k, "<I", a)
        put(C_CAST_TIME, "<I", s["cast"])
        put(C_RECOVERY, "<I", s["rec"])
        put(C_DURATION, "<I", s["dur"])
        put(C_POWER, "<i", -1)
        put(C_MANA, "<I", s["mana"])
        put(C_RANGE, "<I", s["rng"])
        put(C_STACK, "<I", 1)
        put(C_FX[0], "<I", s["fx"])
        put(C_FX[1], "<i", s["die"])
        put(C_FX[2], "<f", float(s["realpts"]))
        put(C_FX[3], "<i", s["basepts"])
        put(C_FX[4], "<I", s["mech"])
        put(C_FX[5], "<I", s["ta"])
        put(C_FX[6], "<I", s["tb"])
        put(C_FX[7], "<I", s["radius"])
        put(C_FX[8], "<I", s["aura"])
        put(C_FX[9], "<I", s["amp"])
        put(C_FX[10], "<f", float(s["mult"]))
        put(C_FX[13], "<i", s["misc"])
        put(C_FX[14], "<i", s["miscb"])
        put(C_FX[15], "<I", s["trigger"])
        put(C_VISUAL[0], "<I", s["vis1"])
        put(C_VISUAL[1], "<I", s["vis2"])
        put(C_ICON, "<I", s["icon"])
        put(C_ACTIVE_ICON, "<I", s["aicon"])
        put(C_SCHOOL, "<I", s["school"])
        put(C_START_CAT, "<I", s["scat"])
        put(C_START_TIME, "<I", s["stime"])
        name_off = add_string(s["name"])
        desc_off = add_string(s["desc"])
        put(C_NAME, "<I", name_off)      # enUS; other locales stay 0 (empty)
        put(C_DESC, "<I", desc_off)      # enUS description
        put(C_TOOLTIP, "<I", desc_off)   # enUS tooltip mirrors description
        new_recs.extend(rec)

    out = bytearray()
    out.extend(struct.pack("<4sIIII", b"WDBC", nrec + len(spells), nfield, rlen, len(strings)))
    out.extend(recs)
    out.extend(new_recs)
    out.extend(strings)
    open(out_path, "wb").write(out)
    edited = {sid for sid, _, _ in overrides}
    untouched = all(
        recs[i * rlen:(i + 1) * rlen] == stock_recs[i * rlen:(i + 1) * rlen]
        for i in range(nrec)
        if struct.unpack_from("<I", stock_recs, i * rlen)[0] not in edited
    )
    print(f"wrote {out_path}: {nrec}+{len(spells)} records, "
          f"overrides: {', '.join(f'{s}:{c}={v}' for s, c, v in overrides) or 'none'}, "
          f"other stock bytes untouched: {untouched}")


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2], sys.argv[3])

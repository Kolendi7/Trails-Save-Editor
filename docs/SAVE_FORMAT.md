# Save format

**English** · [Russian](SAVE_FORMAT_RU.md)

This document describes how the save files of the supported games are built and where the editors find each value. Everything here was found by comparing saves with the game's screens and by reading the game executables; the addresses are the ones the code uses (`src/calvard/save.rs`, `src/crossbell/ed7save.rs`, `src/crossbell/fish.rs`, `src/liberl/liberl_save.rs`, `src/liberl/fish.rs`, `src/erebonia/save.rs`, `src/nayuta/save.rs`).

All numbers are little-endian. Offsets are given from the start of the **unpacked** save data. `u16` / `u32` are unsigned 2- and 4-byte integers, `f32` / `f64` are IEEE floats.

## Contents

- [How a save file is packed](#how-a-save-file-is-packed)
- [Script variables](#script-variables)
- [Calvard: Daybreak, Daybreak II, Horizon](#calvard-daybreak-daybreak-ii-horizon)
- [Crossbell: Zero, Azure](#crossbell-zero-azure)
- [Liberl: Sky 1st Chapter, Sky 2nd Chapter](#liberl-sky-1st-chapter-sky-2nd-chapter)
- [Erebonia: Cold Steel I–IV, Reverie](#erebonia-cold-steel-iiv-reverie)
- [Nayuta: Boundless Trails](#nayuta-boundless-trails)
- [Levels, EXP and stats](#levels-exp-and-stats)
- [New Game+](#new-game)
- [How the editors write a save](#how-the-editors-write-a-save)

## How a save file is packed

This part is about Calvard, Crossbell and Liberl; [Cold Steel, Reverie](#erebonia-cold-steel-iiv-reverie) and [Nayuta](#nayuta-boundless-trails) are packed differently and have their own sections.

These games keep a save in a numbered folder under `Saved Games\Falcom\<game>` (Sky: in its `savedata` folder):

| Game | Folder | File |
|---|---|---|
| Trails through Daybreak / Daybreak II / Trails beyond the Horizon | `saveNNN` | `user.dat` (+ `detail.json`, `icon0.png`) |
| Trails from Zero / Trails to Azure | `dataNNNN` | `savedata.dat` (+ `info.txt`) |
| Trails in the Sky 1st Chapter | `saveNNN` | `user.dat` (+ `detail.json`, `icon0.png`) |
| Trails in the Sky 2nd Chapter | `saveNNN` | `savedata` (a container, see below) |

**Compression.** The data is one zstd frame. The games expect the frame header to hold the content size (frame header descriptor `0xA0`: single segment, 4-byte content size) and the frame to have **no** zstd checksum. A frame written any other way is rejected, so the editors build the header themselves (`compress` in each `save.rs`).

**Checksum (Calvard, Liberl).** The unpacked data starts with:

| Offset | Type | Value |
|---|---|---|
| `0x0` | u32 | 1 |
| `0x4` | u32 | 1 |
| `0x8` | u32 | checksum |

The checksum is CRC32 with the usual reflected table (polynomial `0xEDB88320`), but its initial value is the length of the data after the field (`size - 0xC`) and there is no final XOR. It covers the bytes from `0xC` to the end. In Trails through Daybreak the initial value is `0x1903A4`; the routine is at RVA `0x1E7430` of `kuro.exe`. If the sum is wrong, the game reports the save as corrupted.

**Sums (Crossbell).** Zero and Azure do not use CRC32. The last 8 bytes of the data are two u32: the sum of all u32 before them, and `-(sum + number of those u32)`.

**Size check.** Each game has a fixed size of unpacked data, and the editors use it to tell the games apart:

| Game | Size |
|---|---|
| Trails through Daybreak | `0x1903B0` (1,639,344) |
| Trails through Daybreak II | `0x271918` |
| Trails beyond the Horizon | `0x298C18` |
| Trails from Zero | 155,624 |
| Trails to Azure | 156,732 |
| Trails in the Sky 1st Chapter | `0x1F4008` |
| Trails in the Sky 2nd Chapter | `0x20BD50` |

**The Sky 2nd container.** `savedata` starts with a table of parts: `{u64 offset, u64 size}` for each part, only the offset for the last one (it runs to the end of the file). The first part starts right after the table, so its offset is also the table's length. Part 1 is the zstd frame with the save, part 2 is the slot picture, part 3 is the slot description (date, chapter, place, party, play time). Example: `0x28, 0x11D05 | 0x11D2D, 0xEAFD | 0x2082A` is three parts with a 40-byte table. The editor rewrites part 1 and copies the others back unchanged.

## Script variables

Many counters in Calvard and Liberl are script variables: a u32 that holds `0x40000000 | value`, with the value in the low 30 bits. The editors keep the high bits as they were and only change the low 30 bits (`0x3FFFFFFF`). L.G.C. points, Total SP additions, achievement counters, Total BP, victories and enemies defeated are stored this way.

## Calvard: Daybreak, Daybreak II, Horizon

### Main fields

| Field | Daybreak | Daybreak II | Horizon | Type |
|---|---|---|---|---|
| Character records | `0x9BCE0` × 1000 bytes, 21 | `0x17762C` × 1132, 26 | `0x197398` × 1252, 62 | see below |
| Items | `0xB7068`, ids up to 4503 | `0x196AD8`, up to 4940 | `0x1BB4B0`, up to 4921 | 4 bytes per id |
| Sepith | `0x190178` | `0x270CB8` | `0x297960` | 8 × u32 |
| Mira | `0x190198` | `0x270CD8` | `0x297980` | u32 |
| S-Token / G-Tokens | — | `0x270CDC` | `0x297984` | u32 |
| Casino tokens | — | — | `0x297988` | u32 |
| Play time | `0x1901A8` | `0x270CF0` | `0x297998` | f64, seconds |
| Party line-up | `0x1154C` | `0x41874` | `0x43194` | up to 64 × u16 |
| Current party | — | number `0x41934`, parties from `0x41554`, step `0xC8` | number `0x43624`, from `0x42554`, step `0x188` | |
| Difficulty | `0x11038` | `0x41038` | `0x42038` | u32 |
| Quests | `0x18AB70` | `0x26B1F0` | `0x290798` | 256 × 80 bytes |
| Total SP addition | — | `0x4109C` | `0x4209C` | script variable |
| L.G.C. | `0x11044` | `0x41044` | `0x42044` | 3 × script variable |
| Enemy journal | `0x18FBB8` | `0x270538` | `0x295AE0` | see below |
| Achievements | `0x18FFF8` | `0x270A38` | `0x2976E0` | a byte per id |
| Achievement counters | `0x110D4`, first type 50 | `0x410E8`, first type 55 | `0x420CC`, first type 48 | script variables |
| Fishing notebook | — | `0x2701F8` | `0x2957A0` | 12 bytes per fish |
| DLC flags | mira − `0xA0` | mira − `0xA0` | mira − `0xA0` | bits |

### Character record

| Offset | Type | Value |
|---|---|---|
| +0 | u32 | level |
| +4 | u32 | EXP |
| +8 | u32 | HP |
| +12 | u32 | max HP |
| +16 | u32 | EP (Horizon: a new field, all the following fields are 4 bytes further) |
| +20 | u32 | max EP |
| +24 | u32 | CP |
| +28 | u32 | max CP |
| +32 | 8 × u32 | STR, DEF, ATS, ADF, SPD, AGL, DEX, MOV |
| +64 … +104 | u32 | values the game recalculates itself: RNG +64, Attack +72 / Attack DEF +76, Arts +80 / Arts DEF +84, ACC +92, EVA +96, AEV +100, CRT +104 (%) |

The offsets above are Daybreak's. In Horizon every field from +16 on is shifted by 4 (`stat()` in the code).

| Part | Daybreak | Daybreak II | Horizon |
|---|---|---|---|
| Crafts as shown in the game | 16 × u16 from +340 | 16 × u16 from +468 (EX Chain 502 first) | 16 × u16 from +588 |
| Learned base crafts with levels | — | 8-byte entries from +340: number, 0, 15, 0 | 12-byte entries from +396: number, level, EXP |
| Equipment (Main, Sub, Armor, Shoes, Slot 1, Slot 2) | 6 × u32 from +672 | 6 × u32 from +800 | 6 × u32 from +920 |
| Quartz | — | 6 × u32 from +672 | — |

The save does not say whose a record is. The editors find it from the owner of the equipped weapon (`t_item` +4) and, when there is none, by joining order (`RECORD_CHR` in the code).

### Items

An item's count is at `items + id × 4`. In Daybreak it is one byte (the next byte holds flags, limit 255); in Daybreak II and Horizon it is a u16 (byte +2 holds flags). A new item must also get the "obtained" flag, or the game shows it as unknown.

### Party

The line-up is a list of 64 u16 `t_name` numbers, the rest are `0xFFFF`. After the list come 64 marks (a byte each in Daybreak and Daybreak II, a u32 each in Horizon): `0x1` — a guest who acts alone, `0x2` / `0x4` — only walks along with the party, `0x40` — away from the party now, 262 — an Extra seat (Horizon: Towa and Lapis). Of those without marks the first four are in battle and the next ones in support, as many as there are open seats (u32, 4 bytes before the list, Daybreak II and Horizon); the others are in reserve. Daybreak II and Horizon keep several parties (Horizon has one per route: Van, Rean, Kevin, the finale, Grim Garten). The u32 at the first address of "Current party" is the party number; the party itself is at `start + number × step`.

### Difficulty

The battle difficulty is a u32 (0 Very Easy … 4 Nightmare); 4 bytes before it is the field difficulty (1 Easy, 2 Normal, 3 Hard). Only the low byte is the value: long playthroughs have `0x40000000` in the high bits, which the editor keeps.

### Quests, SP and office rank

A quest record is 80 bytes at `quests + id × 80`: flags at +0x0A (`0x04` = completed), bonus SP at +0x4C (u16). The game counts Total SP as the sum, over completed quests, of the base SP from `t_quest` and the bonus from the save, plus the addition (Daybreak II, Horizon). The office rank follows Total SP (`t_quest`, QuestRank).

### L.G.C.

Three script variables: Law, Gray, Chaos. Levels come from the point thresholds in `t_connect` (LGCParam types 14, 15, 16): Daybreak 0–5, Daybreak II 3–6, Horizon 0–5. When the scale reaches Lv3 in Daybreak, the game gives the Holo Core Mare form of that side.

### Enemy journal and achievements

- Journal: Daybreak and Daybreak II have a byte per enemy at `log + number` (0/1). Horizon has 4 bytes at `log + number × 4`: u16 "recorded" + u16 level at the time of recording.
- Achievements: a byte at `ach + id`: 0 none, 1 completed (the reward is claimed in the game), 3 claimed.
- Condition counters: a script variable at `counters + (type − first type) × 4`.

### Fishing notebook (Daybreak II, Horizon)

12 bytes per fish in notebook order: f32 record length, u32 caught count, u16 record holder (character number), u16 "caught". Rank A is not stored: the game computes it from the record.

### DLC

"DLC box opened" is a bit per set number (`t_dlc` +0) in an array that starts `0xA0` bytes before the mira. A cleared bit puts the box back in the inventory if the DLC is installed in Steam.

## Crossbell: Zero, Azure

### Main fields

| Field | Zero | Azure | Type |
|---|---|---|---|
| Character records | `0x98` × 52 bytes, 12 | `0x94` × 52, 12 | see below |
| Equipment | `0x308` | `0x304` | 5 × u16 per character |
| Crafts | `0xB00`, 10 per character | `0xAFC`, 15 | u16 |
| S-crafts | `0xBF0` | `0xC64` | 5 × u16 per character |
| Orbment | `0xC68` | `0xCDC` | 7 × (u16 quartz, u16 slot level) per character |
| Inventory | `0xDB8` | `0xE2C` | (u16 id, u16 count) list |
| DP (detective points) | `0x19BA8` | `0x19C1C` | u32 |
| Detective rank | DP + 8 | DP + 8 | u32 |
| Mira | `0x19BB8` | `0x19C2C` | u32 |
| Casino tokens | `0x19BC0` | `0x19C34` | u32 |
| Sepith | `0x19BC8` | `0x19C3C` | 7 × u32 |
| Play time | `0x19C10` | `0x19C84` | u32, seconds |
| Fishing Note | `0x19C4C` | `0x19CC0` | 116 bytes per fish |
| Party | `0x1AC04` | `0x1AFE0` | 8 × u16 (`0xFF` = empty) |
| Bond points | `0x1AF59` (3 bytes) | `0x1B334` (12 bytes) | a byte per character |
| Record → character | `0x1AF7C` | `0x1B358` | 12 × u16 `t_name` |
| Combat Notebook journal | `0x1AF90` | `0x1B36C` | see below |
| Story flags | — | `0x1B008` | bits |
| Difficulty | `0x1EF91` | `0x1F36D` | byte: 0 Normal, 1 Hard, 2 Nightmare, 3 Easy |
| Battle counters | `0x1EF9C` | `0x1F378` | u16 |
| System Record | `0x1F078` | `0x1F454` | bits |

### Character record (52 bytes)

| Offset | Type | Value |
|---|---|---|
| +0 | u32 | max HP |
| +4 | u32 | HP |
| +8 | u16 | level |
| +10 | u16 | max EP |
| +12 | u16 | EP |
| +14 | u16 | CP |
| +16 | u32 | EXP |
| +20 | 8 × u16 | STR, DEF, ATS, ADF, DEX, AGL, MOV, SPD |
| +36 | i16 | ACC % |
| +38 | i16 | EVA % |
| +40 | u16 | max CP |

The stats in the record are final values. When equipment or quartz changes, the editor recalculates them the way the game does: base + flat bonuses + the sum of (base × each quartz percentage / 100, rounded toward zero). Max EP is 50 + the Earth sepith price of each unlocked slot level / 4 (`t_sltget`); Azure's master quartz adds to that.

### Inventory

A list of `(u16 id, u16 count)` in the order the items were obtained; it ends at id 0. Removing an item moves the rest up; a new item goes to the end.

### Combat Notebook

After 4 header bytes come 8-byte entries in the order of encounters: u32 monster number (`0x30000000 |` the hex number of its `ms` file) and 4 flag bytes. The list ends where the number has no `0x30` prefix.

| Byte | Meaning |
|---|---|
| [0] | how many times the enemy was hit (up to 255); with more hits the card opens: HP from 1, level and EXP from 4, sepith from 8, resistances from 12, stats and description from 16; in Azure items from 24, all elements from 32 |
| [1] | open elements, bit k: Earth, Water, Fire, Wind, Time, Space, Mirage |
| [2] | open parts of the card; bit `0x80` = the enemy has 7 elements |
| [3] | items: the high half is which ones the enemy has, the low half which ones are open; `0xFF` = full entry |

A fully recorded enemy (the game's tick) has `0F 7F FF` with 4 elements and `7F FF FF` with 7.

### Fishing Note

116 bytes per fish: 4 bytes of places (the last one first, 0 = empty), 50 × u16 caught at each place (their sum is "Caught"), 8 bytes of bait bits (bit k = item 350 + k), u16 rewards received, u16 record. In Azure the fishing duel medals are story flags: bit `f % 8` of byte `0x1B008 + f / 8`.

### Bonds

A byte per character. Zero: Elie, Tio, Randy; 5 points per heart, 13 hearts. Azure: 12 bytes, 2 points per heart, each character has their own heart limit.

## Liberl: Sky 1st Chapter, Sky 2nd Chapter

### Main fields

| Field | Sky 1st | Sky 2nd | Type |
|---|---|---|---|
| Character records | `0x10258C` × 664 bytes, 24 | `0x114594` × 672, 40 | see below |
| Items | `0x11671C`, ids up to 4471 | `0x128A44`, up to 4498 | 4 bytes per id |
| Difficulty | `0x41034` | `0x51034` | script variable (index) |
| Total BP | `0x41054` | `0x51054` | script variable |
| Achievement counters | `0x410D4` | `0x510D4` | script variables, first type 50 |
| Enemies defeated | `0x41168` | `0x51194` | script variable |
| Battles won | `0x412E4` | `0x512E4` | script variable |
| Party line-up | `0x41454` | `0x51454` | up to 32 × u16 |
| Quests | `0x1ED620` | `0x1FF948` | 256 × 80 bytes |
| Enemy journal | `0x1F2628` | `0x209950` | 4 bytes per enemy |
| Achievements | `0x1F3658` | `0x20B3A0` | a byte per id |
| Fishing | — | `0x20A950`, totals `0x20AB50` | 8 bytes per fish |
| Sepith | `0x1F38D8` | `0x20B620` | 7 × u32 + Sepith Mass |
| Mira | `0x1F38F8` | `0x20B640` | u32 |
| Casino medals | — | `0x20B644` | u32 |
| Play time | `0x1F3900` | `0x20B648` | f64, seconds |
| Story flags | from `0xC` | from `0xC` | bits |
| DLC flags | mira − `0xA0` | mira − `0xA0` | bits |

Sepith, mira, medals and play time are at the same distance from the end of the data in both games: sepith at `size − 0x730`, mira at +0x20, medals at +0x24, play time at +0x28.

### Character record

| Offset | Type | Value |
|---|---|---|
| +0 … +48 | 13 × u32 | level, EXP, HP, max HP, EP, max EP, CP, max CP, STR, DEF, ATS, ADF, SPD |
| +360 | 16 × u16 | crafts (`t_skill` numbers) |
| +552 | u32 per slot | quartz (6 slots in 1st, 7 in 2nd) |
| +600 (2nd: +608) | | equipment: weapon, armour, shoes, 2 accessories |
| +620 (2nd: +628) | 6 × u32 | appearance: costume, hair, head… |

A character who has not joined yet has an empty record (HP and max HP 0). The game treats such a character as dead, so a party with them goes straight to the game over screen; when the editor adds such a character, it writes the level with the EXP and stats the game would give (see [Levels, EXP and stats](#levels-exp-and-stats)). 13 residents without a `t_status` row get 200 of each.

### Items

An item is 4 bytes at `items + id × 4`: u16 count, u16 marks (1 = obtained, 2 = seen in the menu). Without the "obtained" mark the item shows "???".

### Quests and BP

A quest record is 80 bytes: flags u16 at +10 (4 = completed in this playthrough, `0x100` = ever completed), bonus BP u16 at +0x4C. The game counts Total BP as the base BP from `t_quest` plus the bonus, over the completed quests; the Total BP variable usually matches it but is updated only when you report at the guild.

### Enemy journal

4 bytes per enemy at `log + number × 4`: u16 "recorded" (1) + u16 level at the time of recording. In New Game+ enemies are 50 levels higher (Sky 2nd: 75), and the journal stores that level; the editor recognises New Game+ from the journal itself.

### Fishing (Sky 2nd)

8 bytes per fish in table order: u16 flags (1 = caught, 2 = rank A), u16 count, f32 record. Total catches Small / Medium / Large are three u32 at `0x20AB50`.

## Erebonia: Cold Steel I–IV, Reverie

The save is a file, `saveNNN.dat` or `autosaveNN.dat`, in `Saved Games\Falcom\ed8` (Cold Steel I), `ed8_2` (II), `ed8_psv3` (III), `ed8_psv4` (IV) and `ed8_psv5` (Reverie). The code is in `src/erebonia/save.rs`; every address is a field of the game's profile there.

- **Cold Steel I, II** — no compression and no checksum; the first u32 is the file size.
- **Cold Steel III, IV** — the file size is the u32 at `0x8`. In IV the u32 at `0xC` is a checksum: CRC32 (polynomial `0xEDB88320`) of the data from `0x10`, the initial value is the length of that data, no final XOR (`ed8_4_PC.exe`, RVA `0x9C010`).
- **Reverie** — the whole file is one zstd frame (level 1, with the content size in the header, no zstd checksum); inside, the header and the checksum are as in Cold Steel IV.

### Main fields

| Field | CS I | CS II | CS III | CS IV | Reverie | Type |
|---|---|---|---|---|---|---|
| File size | 460,992 | 493,976 | 1,311,424 | 1,463,976 | 1,720,032 | bytes, unpacked |
| Character records | `0x480` × 80, 32 | `0x484` × 64, 96 | `0x49C` × 92, 48 | `0x4D8` × 92, 64 | `0x588` × 80, 64 | see below |
| Party | `0x466` | `0x46C` | `0x474` | `0x478` | `0x478` | u16, `0xFFFF` = empty |
| Second party | — | `0x78580` | — | `0x4A8` | `0x500` | the same |
| Support | — | — | `0x494` | `0x4A0` | `0x4F8` | 4 × u16 |
| Equipment | `0xE80`, 7 | `0x1C84`, 8 | `0x349C`, 10 | `0x44D8`, 10 | `0x3788`, 10 | u16 per character, `9999` = empty |
| Orbment | `0x11C0` | `0x26A4` | `0x3F7C` | `0x5358` | `0x4B08` | 9 × u16 per character: master quartz and 8 slots |
| Inventory | `0x40C24`, step 36 | `0x354EC`, step 32 | `0x365A0`, step 32 | `0x36F1C`, step 32 | `0x38E84`, step 16 | see below |
| Sepith | `0x657D4` | `0x66194` | `0x67648` | `0x68244` | `0x80B68` | 7 × u32 |
| Sepith Mass | `0x657F0` | `0x661B0` | `0x67664` | `0x68260` | `0x80B84` | u32 |
| Mira | `0x65814` | `0x661D4` | `0x676A8` | `0x682A4` | `0x80C08` | u32 |
| Casino tokens | — | — | — | `0x682B0` | — | u32 |
| Play time | `0x6B748` | `0x71208` | `0x78440` | `0x7CA58` | `0x95AB0` | f64, seconds |
| Difficulty | `0x67848` | `0x69B1C` | `0x67EEC` | `0x68EF0` | `0x81EF0` | byte |
| Chapter | `0x67824` | `0x69AF8` | `0x67EC4` | `0x68EC8` | `0x81EC8` | u32 |
| Map / slot description | `0x40C` / `0x414` | `0x40C` / `0x414` | `0x414` / `0x41C` | `0x414` / `0x41C` | `0x414` / `0x41C` | strings |
| Rank / AP / bonus AP | `0x6785C`, `0x67860`, `0x678CC` | `0x69B20`, `0x69B24`, `0x69B50` | `0x67EF0`, `0x67EF4`, `0x67EF8` | `0x68EF4`, `0x68EF8`, `0x68EFC` | `0x81EF4`, `0x81EF8`, `0x81EFC` | u32 (RP in Reverie) |
| Rating / class | — | — | `0x67F00`, `0x67F04` | `0x68F04`, `0x68F08` | — | u32 |
| Battle records | `0x671B8` | `0x68E54` | `0x6AF8C` | `0x6BFB0` | `0x84F7C` | u32 in a row |
| Enemy journal | `0x6B750`, step 66, up to 312 | `0x71210`, step 48, up to 512 | `0x6D444`, step 48, up to 512 | `0x6EA58`, step 48, up to 768 | `0x87AB0`, step 48, up to 768 | see below |
| Fishing | `0x66124`, step 164 | `0x66B1C`, step 176 | `0x68BF0`, step 176 | `0x69BF4`, step 176 | `0x82C74`, step 160 | see below |
| Script flags | `0x67418` | `0x692EC` | `0x676B8` | `0x682BC` | `0x80C3C` | bits |

### Character record

| Field | CS I, II | CS III | CS IV, Reverie |
|---|---|---|---|
| Level | +`0x24` u16 | +`0x38` u16 | +`0x40` u16 |
| EXP | +`0x28` u32 | +`0x34` u32 | +`0x3C` u32 |

HP and max HP are u32 at +0 and +4, then EP, max EP, CP, max CP (u16) and STR, DEF, ATS, ADF, DEX, AGL, SPD, MOV, RNG (u16; in Cold Steel IV and Reverie STR, DEF, ATS and ADF are u32). The record number is the character's `t_name` number. An empty place has max HP 0.

### Party

- **Cold Steel I, II:** 4 places in battle, 4 in reserve and a copy of the reserve. While the second list of Cold Steel II is not empty (aboard the *Courageous*), it is the party the menu shows.
- **Cold Steel III, IV:** 4 places in battle, then support and reserve in a row; the support is also written to its own list. Cold Steel IV keeps a second party for the chapters where the group is split. A u32 per character from `0x151DC` holds marks: bit 0 — the character is with you, `0x1000000` — a guest at the end of the party list.
- **Reverie:** two lists of 64 places: the first is the story's party, the second one the Reverie Corridor's. Every character has a word at `0x17F04 + 4 × number` in three sets `0x100` apart: story, Corridor, Daydream episodes. `0x20000000` — available in the Corridor, `0x2000000` — an Extra place, `0x1000000` — a guest.

### Items

The inventory is a list without gaps in the order the items were obtained: u16 number, u16 amount (Reverie: u32 amount at +4). Removing an item moves the rest up.

### Enemy journal

A list of records up to the first empty one: the enemy's name (`char[0x20]`, for example `mon004`) and a u16; its high byte is what is open on the card, `0x7F` — everything. From Cold Steel II on, a u16 at +`0x22` holds the level at the time of the battle, and the game shows the numbers for this level.

### Fishing

- **Cold Steel I, II:** a record `F` per fish: three bytes "a fish of this size was caught", the record length (f32) at +4, the places (6 × u32) and the number caught before it. Angler points are at `0x658D0` / `0x6627C`, Times Fished at `0x673E0` / `0x69264`.
- **Cold Steel III, IV, Reverie:** the record length (f32) at `R`, the record holder (u16) at +4, the number caught (u16) at +6, three size marks at −4, three places (u32) at −`0x10`. *Catches* — pairs "character, number" — are at `0x6ACE0` / `0x6BCE4` / `0x84A64`, *Fish Types Caught* at `0x67F0C` / `0x68F10` / `0x81F10`.

### New Game+ in Cold Steel and Reverie

The bit of the script flag 259 (Cold Steel I), 6403 (II), 771 (III, IV, Reverie).

## Nayuta: Boundless Trails

A slot is a folder `dataNNNN` in `Saved Games\Falcom\Nayuta`: `savedata.dat` (819,200 bytes, not compressed), `info.txt` (the slot description) and `icon0.png`. The last 8 bytes are two sums, as in Zero and Azure: the sum of all u32 before them, and `−(sum + number of those u32)`. The code is in `src/nayuta/save.rs`.

The state of the game is stored twice: from `0x0` the current one, from `0x6040` a slightly earlier one. The editor writes its changes to both.

| Field | Address | Type |
|---|---|---|
| Level | `0x4` | u32 |
| Max HP / HP | `0x8` / `0xC` | f32 |
| STR / DEF / INT | `0x10` / `0x14` / `0x20` | f32 |
| EXP | `0x1FC` | u32 |
| Mira | `0x394` | u32 |
| Play time | `0x464` | u32, frames, 30 per second |
| Script flags | `0x46C` | 5000 × u32 |
| Items | `0x528C` | 992 × u16, the amount by item number |
| Wins over enemies | `0x5CCC` | 186 × byte |
| "Item was shown" | `0x5D8C` | 2 bits per item |

- **Level.** The game calculates the stats from the level (`nys.exe`): HP = 10 × L^1.1 + 30, STR = 2.75 × L^1.2 + 7.5, DEF = 3 × L^1.2 + 5, INT = 2.6 × L^1.18 + 5. A level starts at 3 × (L + 1)³ EXP. Equipment is not included.
- **Difficulty** — the flag 404: 0 Normal, 1 Beginner, 2 Hard, 3 Infinite.
- **New Game+** — the flags 545–555: what was carried over (level, mira, equipment, magic, skills, ratings, food, collection, enemies, shop, shards).
- **Collection** — the items 800–927; the flag `2300 + number` is 1 when the find is given to the museum.
- **Achievements** — the items 600–655; the amount is the progress.

## Levels, EXP and stats

This is how the games themselves count them (`t_status`, `src/growth.rs`); the editors use it for characters who have not joined yet:

- a level `L` starts at `100 × L × (L + 3) × factor` EXP; the factor is the character's own, 0.98…1.02;
- a stat is `base + integer part of (growth × L)`; the save keeps it together with the equipment.

## New Game+

One bit marks a second playthrough. In Calvard and Liberl it is a story flag (bits from `0xC`): 304 in Daybreak, Daybreak II, Horizon and Sky 1st, 404 in Sky 2nd. Zero has the flag 724, Azure 263 (bits from the story flags). The flags next to it are the game's own settings (levels carried over, stronger enemies in Sky); the editors do not touch them.

## How the editors write a save

1. Before writing, the slot is copied to `Backups\<game>\<slot>_<date>_<time>` next to the program.
2. The checksum (or the two sums) is recalculated, if the game has one.
3. The data is compressed as the game expects (content size in the header, no zstd checksum), if the game compresses it; for Sky 2nd the container is rebuilt with the original picture and description.
4. The result is written to a temporary file, unpacked again and compared with the data; only then does it replace the save.

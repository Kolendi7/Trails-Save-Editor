# Trails Save Editor

**English** · [Russian](README_RU.md)

Save editors for **The Legend of Heroes: Trails** on PC (Steam). Pick a game, pick a save slot, change what you
need and write it back — the editor shows everything the way the game does (item icons, character portraits,
enemy pictures, the game's own names and categories) and recalculates the save checksum, so the game loads the
edited save as its own.

| Program | Games | Saves |
|---|---|---|
| **SE-Calvard** — `Calvard-SaveEditor.exe` | Trails through Daybreak · Trails through Daybreak II · Trails beyond the Horizon | `Saved Games\Falcom\Kuro`, `Kuro2`, `Kai` (`user.dat`) |
| **SE-Crossbell** — `Crossbell-SaveEditor.exe` | Trails from Zero · Trails to Azure | `Saved Games\Falcom\Zero`, `Ao` (`savedata.dat`) |
| **SE-Liberl** — `Liberl-SaveEditor.exe` | Trails in the Sky 1st Chapter · Trails in the Sky 2nd Chapter | `Saved Games\Falcom\Trails in the Sky …\savedata` (`user.dat`, `savedata`) |
| **SE-Erebonia** — `Erebonia-SaveEditor.exe` | Trails of Cold Steel I · II · III · IV · Trails into Reverie | `Saved Games\Falcom\ed8`, `ed8_2`, `ed8_psv3`, `ed8_psv4`, `ed8_psv5` (`saveNNN.dat`) |
| **SE-Nayuta** — `Nayuta-SaveEditor.exe` | The Legend of Nayuta: Boundless Trails | `Saved Games\Falcom\Nayuta` (`savedata.dat`) |

## Contents

- [Download and run](#download-and-run)
- [SE-Calvard](#se-calvard)
- [SE-Crossbell](#se-crossbell)
- [SE-Liberl](#se-liberl)
- [SE-Erebonia](#se-erebonia)
- [SE-Nayuta](#se-nayuta)
- [Saving and backups](#saving-and-backups)
- [Keyboard and mouse](#keyboard-and-mouse)
- [Command line](#command-line)
- [Good to know](#good-to-know)
- [Building from source](#building-from-source)
- [License](#license)

## Download and run

1. Download the archive for your games from [Releases](../../releases) and unpack it anywhere.
2. Keep `data.dat` next to the exe — it holds the item icons, portraits, enemy pictures and game tables.
   Without it the editor can't show items, characters or enemies.
3. Start the editor, click the game's cover and then **Continue** on it (or just double-click the cover).
   The save folder is found automatically (`C:\Users\<name>\Saved Games\Falcom\…`); **Browse…** above the slot
   list picks another folder, and a save file can also be dropped onto the window.
4. Select a slot on the left — chapter, location and play time are shown for every slot.
5. Make your changes and click **Save to this slot** or **Save to new slot**.

Close the game or return to its title screen before writing — the game keeps its slots open.

![Choosing a game](docs/screenshot_calvard_games.jpg)

## SE-Calvard

Trails through Daybreak, Daybreak II and Trails beyond the Horizon — one program, the game is chosen on start. Trails
beyond the Horizon II is on the selection screen too, but it isn't released yet and can't be opened.

### General

![General](docs/screenshot_calvard_general.jpg)

Laid out like the game's own notebook, in its textures. Daybreak II and Horizon switch between notebooks (Van / Swin and
Nadia; Van / Rean / Kevin); the notebook of whoever is played in the save opens first.

- **Currency** — mira, S-Tokens or G-Tokens, casino tokens.
- **Difficulty** — Command Battle (Very Easy … Nightmare) and Field Battle (Easy … Hard).
- **Total SP** and the **Office Rank**. The rank is calculated from SP exactly as in the game; «?» shows the thresholds
  and rewards.
- **L.G.C.** — the Law, Gray and Chaos gauges with their levels and the game's chart.
- **Sepith** — Earth, Water, Fire, Wind, Time, Space, Mirage and Sepith Mass.
- **New Game+** — marks the save as a second playthrough: the tutorials are skipped. Nothing is carried over.
- **Geneses** found so far (Daybreak, Daybreak II).
- **Play time** — hours, minutes, seconds.

On this tab a number can be typed in or dragged left/right with the mouse; on the other tabs numbers are typed in.

### Party

![Party](docs/screenshot_calvard_party.jpg)

Lists of character cards: **In party** (4 battle slots), **Support**, **Reserve** and **Can be added**. Click a list title
to collapse it. Drag a card onto another one, or click two cards, to swap them; click a card and then an empty «+» slot
to move it. Dropping a card into *Can be added* removes the character from the party. Van can't be removed.

- **Guest/Extra** — two slots on the right of *In party*. Anyone except Van can go there and acts on their own in battle.
  Towa and Lapis (Horizon) can only be placed there.
- A character who hasn't joined yet gets Van's level with the EXP and stats the game itself would give.
- Some characters are hidden; *About* shows them and the character IDs.
- «⚠ no record» — the character is in the game's data but has no record in the save; the game may crash with them.

### Items

![Items](docs/screenshot_calvard_items.jpg)

Every item with its icon and amount, in the game's own categories: Items, Droplets, Cooking, Weapons, Armor,
Accessories, Quartz, Materials, Key, Holo Cores and DLC, split into the game's sections.

- Search by name; click a name for the item's description.
- Untick **In inventory** to see every item and add the ones you don't have.
- **Set value: All "0" / "1" / "max"** — for all visible items at once; *max* is the item's own limit in the game.
- **DLC** — setting a set to 1 puts its contents into the inventory (for example, *Costume: Fox* gives *Fox Ears*
  and *Fox Tail*), even if the DLC isn't owned; 0 removes them again.
- Internal game entries (spare slots, debug and guest gear, marked ◆) are hidden; *About → Show internal items*
  shows them.

### Battle

![Battle](docs/screenshot_calvard_monsters.jpg)

The enemy log by area:

- on the left — folders of areas (yellow and filled when everything in them is logged) and the enemies with a tick for
  «logged»;
- on the right — the enemy card: portrait, Base Lv, **HP, EXP, STR, DEF, ATS, ADF, SPD**, elemental weaknesses
  (Time, Space and Mirage too where the game shows them), sepith gained and items gained with their drop rates.
  Until an enemy is logged its numbers are shown as «?», like in
  the game.

The numbers follow the game's own formulas for the **difficulty** selected above the list (the save's difficulty
by default) — they were checked against the in-game Enemy Data screens. Ticking an enemy logs it with the level
the game uses; the enemy log achievements and their counter are updated along with it. «Log all» and
«Clear all» work on the whole log.

### Fishing

![Fishing](docs/screenshot_calvard_fishing.jpg)

Daybreak II and Horizon: the fishing notebook. For every fish — caught or not, rank A, the record length and how
many were caught; the first page shows the fishing gear and the whole notebook. A tick in the list means the fish
is caught with rank A, a dash — caught without rank A. The game derives rank A from the record, the editor follows
the same rule.

### Achievements

![Achievements](docs/screenshot_calvard_achievements.jpg)

Like the game's Reward screen: **In progress**, **Completed** and **Claimed**, grouped by section, with counters
and rewards. Click the box to complete an achievement or to uncheck it; right-click a completed one to mark its
reward as claimed (the reward itself is collected in the game).

## SE-Crossbell

Trails from Zero and Trails to Azure.

![Choosing a game](docs/screenshot_crossbell_games.jpg)

### General

![General](docs/screenshot_crossbell_general.jpg)

Lloyd's notebook as a spread.

- **Detective Notebook** — DP and the detective rank. Changing DP also sets the rank the game shows.
- **Mira** and **tokens**, **difficulty**, **play time**.
- **Sepith** — Earth, Water, Fire, Wind, Time, Space and Mirage.
- **Combat Notebook** — battles fought, victories and the other counters.
- **Fishing Notebook** — what is caught; in Azure also the fishing duel medals, a click sets or removes one.
- **New Game+** — marks the save as a second playthrough: the finale opens what an ordinary game doesn't have (the request
  Strange Phenomenon in the Geofront in Zero; the Scarlet Wetlands and locked passages in Azure).

### Party

![Party](docs/screenshot_crossbell_party.jpg)

**In party** (4 slots), **Reserve** (up to 4) and **Can be added** (characters who have joined), with the same
drag-and-drop as in SE-Calvard. Guests (KeA, Renne…) are added and removed by the story.

### Items

![Items](docs/screenshot_crossbell_items.jpg)

Every item with its icon and amount in the game's categories, search by name, descriptions, **In inventory** and
**Set value: All "0" / "1" / "max"**.

### Combat

![Combat](docs/screenshot_crossbell_monsters.jpg)

The Combat Notebook by area: the enemy's picture and description, level, HP, EXP, STR, DEF, ATS, ADF, SPD and
elemental efficacy for the difficulty you pick. A tick — the entry is fully logged, a dash — a partial entry;
only full entries are counted in *Information Recorded*, as in the game.

### Fishing

![Fishing](docs/screenshot_crossbell_fishing.jpg)

The Fishing Note: what is caught, the record and how many times; pale text tells where and with what bait the fish
is caught. Trails to Azure also has the TOP page with the fishing duel medals — a medal is both the duel victory
and the item.

### System Record

![System Record](docs/screenshot_crossbell_record.jpg)

The game's records: click an icon to obtain or remove it; hover it for its name and description.

## SE-Liberl

Trails in the Sky 1st Chapter and 2nd Chapter (the remakes).

### General

![General](docs/screenshot_liberl_general.jpg)

The Bracer Notebook as in the game.

- **Rank** and **Total BP** — the rank is calculated from BP.
- **Mira**, medals (2nd Chapter), **difficulty** and **sepith**.
- **Requests, battle victories, enemies defeated** and **play time**. The game updates the time and difficulty in the slot
  description on its next save.
- **New Game+** — marks the save as a second playthrough: the tutorials are skipped. The enemies' level stays the same.
- The right page is the game's text: Estelle's history up to the slot's chapter (1st Chapter) or the guild protocol
  (2nd Chapter).

### Party

![Party](docs/screenshot_liberl_party.jpg)

Party order with the same drag-and-drop as in the other editors. A character added before they join the story gets
Estelle's level with the EXP and stats the game itself would give. «⚠ guest» — the game may crash with them in the party.
Some characters are hidden; *About* shows them.

### Items

![Items](docs/screenshot_liberl_items.jpg)

Any item by the game's Item menu tabs, with the game's icons, search, descriptions, **In inventory** and
**Set value: All "0" / "1" / "max"**. DLC sets put their contents into the inventory, as in SE-Calvard.

### Enemies

![Enemies](docs/screenshot_liberl_monsters.jpg)

The Enemy List laid out like the game's screen: HP, STUN, EXP and the parameters for the chosen difficulty,
elements, status resistances, drops and the enemy model. The tick logs an enemy; until then its numbers are «?».

### Fishing

![Fishing](docs/screenshot_liberl_fishing.jpg)

2nd Chapter: what is caught, how many, the record and rank A; *Fish Caught* — totals and rods.

### Achievements

![Achievements](docs/screenshot_liberl_achievements.jpg)

Click the box to complete an achievement or to uncheck it; the slider is the counter of its condition.

## SE-Erebonia

Trails of Cold Steel I–IV and Trails into Reverie. The Note pages are drawn with the game's own textures.

![Choosing a game](docs/screenshot_erebonia_games.jpg)

### General

![General, Cold Steel](docs/screenshot_erebonia_general.jpg)

![General, Cold Steel IV](docs/screenshot_erebonia_general_cs4.jpg)

![General, Reverie](docs/screenshot_erebonia_general_reverie.jpg)

- **Note → Main** — the student's page (Cold Steel I, II), the instructor's license (III), Special Ops. (IV) or the three
  notebooks of Rean, Lloyd and Rufus (Reverie). The rank follows AP (RP in Reverie), «?» shows the thresholds and rewards;
  in Cold Steel III and IV the rating, the grade and the medals are linked.
- **Combat records** — battles, victories, link attacks, bursts and the rest.
- **Mira**, casino tokens (Cold Steel IV), U-Material and Phantasmal Shards (Reverie), **difficulty**, **sepith**,
  **play time**.
- **New Game+** — opens what an ordinary game doesn't have: another exchange list (Cold Steel I), three pickups and the
  Black Records scenes (II), Black Zemurian Ore weapons as early as Chapter 4 (III). In Cold Steel IV and Reverie it only
  skips the tutorials.

### Party

![Party](docs/screenshot_erebonia_party.jpg)

**In party**, **Support** (Cold Steel III, IV, Reverie), **Reserve** and **Can be added**, with the same drag-and-drop as in
the other editors. Cold Steel IV and Reverie have two **Guest/Extra** slots; anyone can go there.

### Items

![Items](docs/screenshot_erebonia_items.jpg)

Any item by the game's Item menu tabs, with icons, search, descriptions, DLC sets, **In inventory** and **Set value**.

### Battle

![Battle](docs/screenshot_erebonia_monsters.jpg)

The enemy log like the game's Monster Guide: level, HP, EXP and the stats for the chosen difficulty, elements, sepith, items,
Unbalance and Status Efficacy. A tick — the entry is fully logged, a dash — a partial one. *Record* — the combat records.

### Fishing

![Fishing](docs/screenshot_erebonia_fishing.jpg)

The Fishing Book: the record, how many were caught, the effect, rewards by size and places (pale — where else it lives).
*Record* — Times Fished, angler points and rank, rods. A tick sets the largest size and every place the book has room for.

## SE-Nayuta

The Legend of Nayuta: Boundless Trails.

### General

![General](docs/screenshot_nayuta_general.jpg)

**Level** — HP, STR, DEF, INT and EXP follow it by the game's own formulas — **mira**, **difficulty**, **New Game+** and
**play time**. On the right — how much is collected: medals, quests, equipment, enemies, dishes and the rest.

### Items

![Items](docs/screenshot_nayuta_items.jpg)

Equipment, arts, dishes, ingredients, collectibles and event items, with icons, search and descriptions. For a collectible
the tick means that it is given to the museum.

### Enemies

![Enemies](docs/screenshot_nayuta_enemies.jpg)

The enemy log by place and season; the card shows the photo, level, HP, STR, DEF, mira and the drop.

### Achievements

![Achievements](docs/screenshot_nayuta_achievements.jpg)

Click an icon to obtain an achievement or to remove it.

## Saving and backups

- **Save to this slot** writes the changes into the selected slot.
- **Save to new slot** writes the edited save into a slot you choose; an occupied slot is overwritten. Only the
  game's regular slots are offered — autosaves, Clear Data and Backup slots are marked in the slot list.
- **Discard changes** returns everything to how it was when the slot was opened.
- Before every write, the slot is copied to the **`Backups`** folder next to the program (`Backups\<game>\<slot>_<date>_<time>`;
  *About* opens it), so any slot can be restored by copying it back.
- The checksums are recalculated, and the written file is read back and compared before the editor reports success.

## Keyboard and mouse

| Key | Action |
|---|---|
| Ctrl+S | Save to this slot |
| Ctrl+F | Search across all tabs |
| Up / Down | Previous / next slot |
| Ctrl + mouse wheel | Zoom the window |
| Middle mouse button | Auto-scroll a list (move the mouse up or down) |

A click on a list title or a folder collapses it. Light and dark theme — the button at the top right. Short tips are shown on the first start (*Tips* shows them
again).

## Command line

Every editor also works without its window. The keys are the same in all five:

```
Calvard-SaveEditor list   --title horizon
Calvard-SaveEditor info   save043
Calvard-SaveEditor set    save043 mira=999999 difficulty.command=Hard
Calvard-SaveEditor export save043 save043.json
Calvard-SaveEditor import save043 save043.json --check
```

`info` shows every value of the window with its key, `export` / `import` pass them through JSON, `--to <slot>` writes to
another slot, `--check` only shows what would change. A slot is a path to its folder or file. The slot is backed up before
writing here too; if any value is wrong, nothing is written. `help` lists everything.

## Good to know

- These are unofficial fan tools. Keep your own copies of your saves.
- Adding characters, items or story-only gear far ahead of the story can confuse the game (missing models, empty
  weapon slots). Try such edits on a new slot first.
- Daybreak doesn't store Total SP — it adds it up from completed quests; the editor writes the difference into the
  quests' bonuses, so SP can't change before the first quest is completed.
- Trails from Zero and Trails to Azure load models per story chapter: a character who isn't in the party at this
  point of the story may appear with someone else's model.

## Building from source

You need Windows, [Rust](https://rustup.rs) 1.88 or newer (edition 2024) and Visual Studio Build Tools (the C++
compiler and the Windows SDK — for the exe icons).

```
cargo build --release
```

The five `*-SaveEditor.exe` end up in `target\release`.
The repository contains no game data: put `data.dat` from a release archive next to the exe.

The save formats (offsets, checksums, compression) are described in [docs/SAVE_FORMAT.md](docs/SAVE_FORMAT.md) and
implemented in `src/calvard/save.rs`, `src/crossbell/ed7save.rs`, `src/liberl/liberl_save.rs`, `src/erebonia/save.rs` and
`src/nayuta/save.rs`; the windows are in `src/*_save_main.rs` and the shared `src/gui_common.rs`, the command line is in
`src/save_cli.rs`.

The source code has comments in English and Russian that explain what each part does.

## License

Trails Save Editor is made by **Kolendi** ([Kolendi7](https://github.com/Kolendi7)).

The code is released under the [MIT License](LICENSE).

The button icons (`src/icons/*.svg`, except the `*_save.svg` ones) are
from [Lucide](https://lucide.dev) and are licensed under the ISC License — see `src/icons/LICENSE`.

The Legend of Heroes, Trails through Daybreak, Trails beyond the Horizon, Trails from Zero, Trails to Azure, Trails in the
Sky, Trails of Cold Steel, Trails into Reverie and The Legend of Nayuta are trademarks of Nihon Falcom Corporation. This
project is not affiliated with or endorsed by Nihon Falcom. The item icons, portraits, enemy pictures and game texts in `data.dat` belong to Nihon Falcom and are
not covered by the MIT License.

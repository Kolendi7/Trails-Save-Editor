Erebonia Save Editor 0.1 — Trails of Cold Steel I–IV, Trails into Reverie (PC)

Unofficial fan tool. Keep backups of your saves.

──────────────────────────────── REQUIREMENTS

  data.dat must be next to Erebonia-SaveEditor.exe: it holds the game covers, icons, portraits and
  the item, character and place tables. Without it the editor can't show item and character names.

──────────────────────────────── HOW TO USE

  1. Run Erebonia-SaveEditor.exe and choose Cold Steel I, II, III, IV or Reverie.
  2. The editor looks under Saved Games\Falcom in ed8, ed8_2, ed8_psv3, ed8_psv4
     and ed8_psv5 (Reverie). Use Browse to choose a different folder.
     You can also drag a saveNNN.dat file onto the window.
  3. Select a slot on the left, edit on the tabs and press «Save to this slot» (Ctrl+S)
     or «Save to new slot» — the selected slot then stays as it was.

──────────────────────────────── TABS

  General   — mira, casino tokens (CS-4 only), difficulty, sepith and Sepith Mass, combat records (Combat History), play time.
              The game updates time and difficulty in the slot description on the next save.
              The New Game+ tick turns a normal save into a «second playthrough»
              and opens what a normal game doesn't have: another exchange list at Mihct's (CS-1), three
              pickups and the Black Records scenes (CS-2), Black Zemurian Ore weapons from Professor
              Schmidt as early as Chapter 4 (CS-3). In CS-4 and Reverie it only skips the tutorials.
              Rank (CS-1…CS-4) follows AP, in Reverie — RP; «?» shows the thresholds and rewards.
              CS-3 and CS-4: the rating, the grade and the medals are linked — editing one changes the rest.
              Reverie: U-Material and Phantasmal Shards, three notebooks (Rean, Lloyd, Rufus).
  Party     — drag a card or click two cards to swap them.
              Click a list title («In party», «Reserve»…) to collapse it.
              CS-3, CS-4 and Reverie have separate battle, support and reserve groups.
              CS-4 and Reverie: two Guest/Extra slots on the right. Anyone can go there and will follow
              the party as a guest. A card tagged «Guest/Extra only» goes nowhere else.
              Some characters (◆) are hidden; show them and the character IDs in «About».
              Try guests and characters who are not in the story yet in a new slot.
  Items     — the amount of any item by the game's menu tabs, with the game icons.
              Untick «In inventory» to add a new one. Click a name for its description.
              «All "max"» gives every visible item its limit in the game.
              Internal items (◆) are hidden; show them in «About».
  Battle    — the enemy log, like the game's Note → Battle: sections by area, a tick — fully
              logged, a dash — partial entry; click the box to log or remove an enemy.
              Enemy card: LV, HP, EXP, stats (CS-2 — LV only), description, elements, sepith,
              items, Unbalance and Status Efficacy. Record — combat records.
  Fishing   — the Fishing Book, like the game's Note → Fishing: a fish's record and catch count,
              Effect, rewards by size, locations (pale — where else it bites). The tick sets the largest
              size and every location the book has room for. Record — Times Fished, angler points, rods.

  Numbers: click and type, or drag left/right.

──────────────────────────────── SAFETY

  • The editor recalculates the CS-4 and Reverie checksum. The load screen may show old values until
    you save again in the game.
  • Before writing, the slot is copied to the «Backups» folder next to the program (name with date and time).
  • The written file is read back and compared; on a mismatch the previous slot is left untouched.
  • Unsaved changes: the program asks before switching slots or closing.
  • The slot list refreshes itself when something changes in the save folder.

──────────────────────────────── COMMAND LINE

  Erebonia-SaveEditor info <save file>   — what is in the slot: game, map, time, difficulty, mira,
                                           sepith, characters, item count.
  Erebonia-SaveEditor help               — every command: list, info, export, import, set.

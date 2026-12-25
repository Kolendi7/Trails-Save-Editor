Nayuta Save Editor 0.1 — The Legend of Nayuta: Boundless Trails (PC)

Unofficial fan tool. Keep backups of your saves.

──────────────────────────────── REQUIREMENTS

  data.dat must be next to Nayuta-SaveEditor.exe: it holds the game cover, icons, enemy photos and
  the item and enemy tables. Without it the editor can't show names.

──────────────────────────────── HOW TO USE

  1. Run Nayuta-SaveEditor.exe and choose the game.
  2. The editor looks for saves in Saved Games\Falcom\Nayuta. Use Browse to choose a different
     folder. You can also drop a savedata.dat file onto the window.
  3. Pick a slot on the left, edit the tabs and press «Save to this slot» (Ctrl+S)
     or «Save to new slot» — then the selected slot stays as it was.

──────────────────────────────── TABS

  General   — level, mira, difficulty, New Game+, play time. The level sets HP, STR, DEF, INT and EXP by
              the game's own formulas. Your progress is on the right: medals, quests, gear, enemies, dishes…
              The game updates the time and difficulty in the slot description on the next save.
  Items     — item amounts by the game's menu sections, with icons. Untick «In inventory» to add a new
              one. Click a name for its description.
              «All "max"» gives every visible item its limit in the game.
              Collectibles: the tick means the find is donated to the museum.
              Internal items are hidden; show them in «About».
  Enemies   — the enemy log by area and season: a tick — logged. Click a name for the card:
              photo, level, HP, STR, DEF, mira, drop, description.
  Achievements — click an icon: obtained or not; hover for its name and condition.

  Numbers: click and type; on the General tab you can also drag them left/right.

──────────────────────────────── SAFETY

  • Before writing, the slot is copied to the «Backups» folder next to the program (name with date and time).
  • The save checksum is recalculated. The written file is read back and compared; on a mismatch the
    previous slot is left untouched.
  • A save holds two copies of the game state: the current one and a slightly earlier one.
    Edits are written to both.
  • Unsaved changes: the program asks before switching slots or closing.
  • The slot list refreshes itself when something changes in the save folder.

──────────────────────────────── COMMAND LINE

  Nayuta-SaveEditor list [folder]         — slots: number, time, chapter, difficulty, place, date.
  Nayuta-SaveEditor info <slot folder>    — what is in the slot.
  Nayuta-SaveEditor help                  — every command: list, info, export, import, set.

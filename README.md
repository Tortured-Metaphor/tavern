# tavern

A CLI that generates random fantasy taverns — names, menus, drinks, barkeeps, and rumors.

Companion to [loot-cli](https://crates.io/crates/loot-cli). Loot the dungeon, then hit the tavern.

## Install

```bash
cargo install tavern-cli
```

Or from source:

```bash
cargo install --git https://github.com/Tortured-Metaphor/tavern
```

The installed binary is named `tavern`.

## Usage

```bash
# Full tavern experience (name, barkeep, menu, drinks, rumor)
tavern

# Just the menu
tavern --menu

# Grab a drink
tavern --drink

# Hear a rumor
tavern --rumor

# Meet the barkeep
tavern --barkeep

# Everything at once (same as default)
tavern --full
```

## Example Output

```
  The Wobbly Basilisk
  The floorboards are sticky with something that isn't ale.

  Barkeep:
    Greta — a half-orc with surprisingly delicate hands
    They polish the same glass for the entire conversation.

  Menu:
    5g  Suspicious Stew (Heals 2 HP, -1 Trust)
    12g Ambitious Roast (+2 Strength, Mild hallucinations)
    3g  Day-Old Gruel (Heals 3 HP, Nothing. It's just food. Weird, right?)

  Drinks:
    4g  Dragon's Ale — Goes down smooth. Comes back swinging.
    8g  Dwarvish Moonshine — The glass is warm. It shouldn't be warm.

  Overheard at the bar:
    "The thieves' guild is hiring. Benefits include dental and plausible deniability."
```

## License

MIT

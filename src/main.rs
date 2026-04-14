use clap::Parser;
use rand::seq::SliceRandom;
use rand::Rng;

#[derive(Parser)]
#[command(name = "tavern")]
#[command(about = "Generate a random fantasy tavern")]
struct Cli {
    /// Show the full menu
    #[arg(short, long)]
    menu: bool,

    /// Just get a drink
    #[arg(short, long)]
    drink: bool,

    /// Hear a rumor
    #[arg(short, long)]
    rumor: bool,

    /// Meet the barkeep
    #[arg(short, long)]
    barkeep: bool,

    /// The full tavern experience (all of the above)
    #[arg(short, long)]
    full: bool,
}

fn gen_tavern_name() -> (String, String) {
    let mut rng = rand::thread_rng();

    let adjectives = [
        "Wobbly", "Drunken", "Crooked", "Gilded", "Rusty",
        "Whispering", "Belligerent", "Soggy", "Limping",
        "Cackling", "Sulking", "Prancing", "Bewildered",
        "Suspicious", "Reluctant", "Furious", "Melancholy",
        "Overconfident", "Scheming", "Bashful", "Feral",
        "Retired", "Hungover", "Polite", "Disgraced",
    ];

    let creatures = [
        "Basilisk", "Goblin", "Griffin", "Wyvern", "Troll",
        "Badger", "Kraken", "Minotaur", "Phoenix", "Wyrm",
        "Chimera", "Manticore", "Owlbear", "Cockatrice",
        "Harpy", "Hydra", "Pegasus", "Imp", "Salamander",
        "Merchant", "Bard", "Peasant", "Tax Collector",
    ];

    let adj = adjectives.choose(&mut rng).unwrap();
    let creature = creatures.choose(&mut rng).unwrap();
    let name = format!("The {} {}", adj, creature);

    let vibes = [
        "The floorboards are sticky with something that isn't ale.",
        "A lute plays softly in the corner. Nobody is playing it.",
        "The fire crackles warmly. Too warmly. Suspiciously warmly.",
        "Every patron stops talking when you walk in. Then resumes.",
        "The chandelier is made of antlers. Some of them are fresh.",
        "Smells like old leather, pipe smoke, and poor life choices.",
        "The sign outside is misspelled. On purpose, apparently.",
        "A cat sits on the bar. The barkeep takes orders from it.",
        "The dartboard has a portrait pinned to it. It's the mayor.",
        "There's a sword stuck in the ceiling. Nobody mentions it.",
        "The menu is carved into the table. So are several threats.",
        "A wanted poster on the wall looks suspiciously like you.",
    ];

    let vibe = vibes.choose(&mut rng).unwrap().to_string();
    (name, vibe)
}

fn gen_food_item() -> String {
    let mut rng = rand::thread_rng();

    let adjectives = [
        "Suspicious", "Mystery", "Day-Old", "Flame-Kissed",
        "Questionable", "Regrettable", "Hearty", "Lukewarm",
        "Vengeful", "Ambitious", "Experimental", "Forbidden",
        "Unlabeled", "Twice-Cursed", "Fermented", "Aggressively Seasoned",
    ];

    let foods = [
        "Stew", "Pie", "Broth", "Porridge", "Bread Bowl",
        "Roast", "Kebab", "Dumpling Platter", "Meat Loaf",
        "Cheese Wheel", "Sausage Link", "Gruel", "Haunch",
        "Steak of Unknown Origin", "Turnip Surprise",
    ];

    let effects = [
        ("Heals 2 HP", "-1 Trust"),
        ("Heals 5 HP", "-3 Dignity"),
        ("+2 Strength", "Mild hallucinations"),
        ("+4 Courage", "Temporary blindness"),
        ("Restores stamina", "You glow faintly for an hour"),
        ("+1 Wisdom", "Uncontrollable honesty"),
        ("Heals 10 HP", "You owe the chef a favor"),
        ("+3 Charisma", "Your voice drops two octaves"),
        ("Full restore", "You forget your name for 10 minutes"),
        ("Cures poison", "Causes different poison"),
        ("+2 Luck", "Everything smells purple"),
        ("Heals 3 HP", "Nothing. It's just food. Weird, right?"),
    ];

    let adj = adjectives.choose(&mut rng).unwrap();
    let food = foods.choose(&mut rng).unwrap();
    let (good, bad) = effects.choose(&mut rng).unwrap();
    let price = rng.gen_range(2..=25);

    format!(
        "    \x1b[33m{}g\x1b[0m  {} {} \x1b[2m({}, {})\x1b[0m",
        price, adj, food, good, bad
    )
}

fn gen_drink() -> String {
    let mut rng = rand::thread_rng();

    let adjectives = [
        "Dragon's", "Goblin's", "Witch's", "Fool's",
        "Liquid", "Distilled", "Barrel-Aged", "Bootleg",
        "Explosive", "Dwarvish", "Elvish", "Smuggled",
        "Volcanic", "Midnight", "Fermented", "Accursed",
    ];

    let drinks = [
        "Ale", "Mead", "Grog", "Whiskey", "Stout",
        "Courage", "Regret", "Tears", "Remedy", "Brew",
        "Nectar", "Sludge", "Tonic", "Moonshine",
        "Draught", "Firewater", "Elixir",
    ];

    let notes = [
        "Tastes like a campfire made a promise.",
        "Goes down smooth. Comes back swinging.",
        "The glass is warm. It shouldn't be warm.",
        "Pairs well with bad decisions.",
        "Garnished with something that used to be alive.",
        "The bartender won't make eye contact while pouring it.",
        "Two drink minimum. Three drink regret.",
        "Served in a goblet. The goblet is growling.",
        "Has a little umbrella. The umbrella is on fire.",
        "You've had worse. You think.",
        "It's got a worm in it. The worm seems happy.",
        "Technically a potion. Legally a beverage.",
    ];

    let adj = adjectives.choose(&mut rng).unwrap();
    let drink = drinks.choose(&mut rng).unwrap();
    let note = notes.choose(&mut rng).unwrap();
    let price = rng.gen_range(1..=12);

    format!(
        "    \x1b[33m{}g\x1b[0m  {} {} \x1b[2m— {}\x1b[0m",
        price, adj, drink, note
    )
}

fn gen_barkeep() -> String {
    let mut rng = rand::thread_rng();

    let names = [
        "Greta", "Bork", "Sal", "Nix", "Dolly", "Vex",
        "Hobb", "Marge", "Flint", "Bruna", "Wick", "Tusk",
        "Peg", "Grim", "Dottie", "Slab", "Fig", "Moss",
    ];

    let descriptors = [
        "a half-orc with surprisingly delicate hands",
        "a retired adventurer with one eye and no patience",
        "a dwarf standing on two other dwarves in a trenchcoat",
        "a tiefling who insists this is just a side gig",
        "an elf who has been tending bar for 400 years and is tired",
        "a gnome on a very tall stool",
        "a human who claims to be a dragon in disguise",
        "a halfling who can reach every shelf and won't explain how",
        "a golem made of old kegs and held together by spite",
        "an ex-wizard who lost their magic in a bet",
        "a sentient suit of armor filled with bees",
        "someone who just says 'I work here' when asked anything personal",
    ];

    let quirks = [
        "They polish the same glass for the entire conversation.",
        "They give unsolicited life advice between orders.",
        "They slide your drink to you from an impossible distance.",
        "They remember every regular's name. Yours is wrong.",
        "They hum a song that doesn't exist yet.",
        "They wink at you. It means nothing. Or everything.",
        "They claim to have killed a god once. Nobody argues.",
        "They keep a crossbow under the bar. It's loaded with olives.",
        "They've banned seven people tonight. It's only 6 PM.",
        "They write your order down in a language that hasn't been invented.",
    ];

    let name = names.choose(&mut rng).unwrap();
    let desc = descriptors.choose(&mut rng).unwrap();
    let quirk = quirks.choose(&mut rng).unwrap();

    format!(
        "    \x1b[1m{}\x1b[0m — {}\n    \x1b[2m{}\x1b[0m",
        name, desc, quirk
    )
}

fn gen_rumor() -> String {
    let mut rng = rand::thread_rng();

    let rumors = [
        "They say the dungeon to the east has been cleared. They say that every week.",
        "A dragon was spotted near the mountains. Or it was a really big chicken. Reports vary.",
        "The king's advisor is secretly three kobolds. Everyone knows. Nobody cares.",
        "Someone found a magic sword in the lake. It won't stop talking about its ex.",
        "The thieves' guild is hiring. Benefits include dental and plausible deniability.",
        "A wizard turned the mayor into a frog. Productivity is up 200%.",
        "The haunted forest isn't haunted. The ghosts just like the ambiance.",
        "There's a bounty on the bandit king. He placed it himself for the publicity.",
        "The local blacksmith forged a legendary blade. He's using it to butter toast.",
        "A portal opened in the town square. It leads to a slightly worse version of here.",
        "The bard's college rejected someone last week. He burned it down. With a song.",
        "The princess doesn't need rescuing. She's running a very successful dungeon consultancy.",
        "Someone tried to rob the bank. The bank robbed them back. Legally.",
        "The necromancer on the hill is raising the dead. They're mostly doing yard work.",
        "A merchant is selling potions of invisibility. Nobody can find his shop.",
        "The old bridge is guarded by a troll who charges a toll. He accepts exact change only.",
        "War is coming. Or it's already here. Depends on who you ask.",
        "The oracle predicted the future. Then immediately asked for a refund.",
    ];

    let rumor = rumors.choose(&mut rng).unwrap();
    format!("    \x1b[2m\"{}\"\x1b[0m", rumor)
}

fn main() {
    let cli = Cli::parse();
    let show_all = cli.full || (!cli.menu && !cli.drink && !cli.rumor && !cli.barkeep);

    let (name, vibe) = gen_tavern_name();
    let reset = "\x1b[0m";
    let dim = "\x1b[2m";

    println!();
    println!("  \x1b[1m\x1b[33m{}{}\x1b[0m", name, reset);
    println!("  {dim}{}{reset}", vibe);

    if show_all || cli.barkeep {
        println!();
        println!("  \x1b[1mBarkeep:\x1b[0m");
        println!("{}", gen_barkeep());
    }

    if show_all || cli.menu {
        println!();
        println!("  \x1b[1mMenu:\x1b[0m");
        let mut rng = rand::thread_rng();
        let food_count = rng.gen_range(3..=5);
        for _ in 0..food_count {
            println!("{}", gen_food_item());
        }
    }

    if show_all || cli.drink {
        println!();
        println!("  \x1b[1mDrinks:\x1b[0m");
        let mut rng = rand::thread_rng();
        let drink_count = rng.gen_range(3..=5);
        for _ in 0..drink_count {
            println!("{}", gen_drink());
        }
    }

    if show_all || cli.rumor {
        println!();
        println!("  \x1b[1mOverheard at the bar:\x1b[0m");
        println!("{}", gen_rumor());
    }

    println!();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tavern_name_starts_with_the() {
        let (name, vibe) = gen_tavern_name();
        assert!(name.starts_with("The "));
        assert_eq!(name.split_whitespace().count(), 3, "expected 'The <adj> <creature>', got {name:?}");
        assert!(!vibe.is_empty());
    }

    #[test]
    fn food_item_has_price_and_effects() {
        let s = gen_food_item();
        assert!(s.contains('g'), "expected gold price marker in {s:?}");
        assert!(s.contains('(') && s.contains(')'), "expected effects parens in {s:?}");
        assert!(s.contains(','), "expected good/bad effect separator in {s:?}");
    }

    #[test]
    fn drink_has_price_and_note() {
        let s = gen_drink();
        assert!(s.contains('g'));
        assert!(s.contains('—'), "expected em-dash note separator in {s:?}");
    }

    #[test]
    fn barkeep_has_name_and_quirk() {
        let s = gen_barkeep();
        assert!(s.contains('—'));
        assert!(s.contains('\n'), "expected two-line barkeep block in {s:?}");
    }

    #[test]
    fn rumor_is_quoted() {
        let s = gen_rumor();
        assert!(s.contains('"'));
    }

    #[test]
    fn generators_produce_variety() {
        let mut names = std::collections::HashSet::new();
        for _ in 0..50 {
            names.insert(gen_tavern_name().0);
        }
        assert!(names.len() > 1, "tavern names should not all be identical across 50 samples");
    }
}

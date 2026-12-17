//! ccgotchi CLI.
//!
//!   ccgotchi statusline                 read Claude Code or Antigravity JSON on stdin, print the line
//!   ccgotchi setup [claude|agy|all]     install into detected CLI(s) (or a specific target)
//!   ccgotchi restore [claude|agy|all]   undo setup (restore previous statusLine)
//!   ccgotchi config                     show current settings
//!   ccgotchi pet <name>                 cat | rabbit | duck | ... | off
//!   ccgotchi shiny on|off               rainbow (shiny) pet
//!   ccgotchi barstyle <s>               dots | block | shade | square | slant | battery
//!   ccgotchi barcolor auto|mono
//!   ccgotchi resetfmt <f>               eta | arrow | paren | cn | off
//!   ccgotchi modelline <m>              inline | top  (model name on its own line)
//!   ccgotchi show <seg> on|off          model | 5h | 7d | ctx
//!   ccgotchi petcolor <c>               auto | orange | pink | blue | ...
//!   ccgotchi lang <l>                   en | zh | ja | ko
//!
//! For point-and-click config, use the ccgotchi tray app instead.

use ccgotchi as cc;
use std::io::Read;

const PETS: &[&str] = &[
    "off", "cat", "chonk", "rabbit", "duck", "goose", "owl", "penguin", "turtle", "snail", "dragon",
    "octopus", "axolotl", "ghost", "robot", "blob", "cactus", "mushroom", "capybara",
];

const SEGS: &[&str] = &["model", "5h", "7d", "ctx"];

fn print_config() {
    let on = |b: bool| if b { "on" } else { "off" };
    println!("ccgotchi config ({}):", cc::base_dir().display());
    println!("  pet       = {}", cc::get_pet());
    println!("  petcolor  = {}", cc::get_pet_color());
    println!("  shiny     = {}", on(cc::get_pet_shiny()));
    println!("  barstyle  = {}", cc::get_bar_style());
    println!("  barcolor  = {}", cc::get_bar_color());
    println!("  resetfmt  = {}", cc::get_reset_fmt());
    println!("  modelline = {}", cc::get_modelline());
    println!("  lang      = {}", cc::get_lang());
    let segs: Vec<String> = SEGS.iter().map(|s| format!("{}={}", s, on(cc::get_show(s)))).collect();
    println!("  segments  = {}", segs.join(" "));
    let targets: Vec<String> = cc::Target::ALL
        .iter()
        .map(|&t| {
            let state = if cc::is_installed_for(t) {
                "installed"
            } else if t.is_present() {
                "not installed"
            } else {
                "not found"
            };
            format!("{} ({})", t.display_name(), state)
        })
        .collect();
    println!("  targets   = {}", targets.join(" · "));
}

fn help() {
    println!(
        "ccgotchi — Claude Code & Antigravity CLI statusline with usage bars + an animated pet\n\n\
         USAGE:\n  \
           ccgotchi setup [claude|agy|all]    install into detected CLI(s) (or a specific one)\n  \
           ccgotchi restore [claude|agy|all]  undo setup (restore previous statusLine)\n  \
           ccgotchi config                    show current settings\n  \
           ccgotchi pet <name>                {pets}\n  \
           ccgotchi shiny on|off              rainbow (shiny) pet\n  \
           ccgotchi barstyle <s>              dots|block|shade|square|slant|battery\n  \
           ccgotchi barcolor auto|mono\n  \
           ccgotchi resetfmt <f>              eta|arrow|paren|cn|off\n  \
           ccgotchi modelline <m>             inline|top (model on its own line)\n  \
           ccgotchi show <seg> on|off         model|5h|7d|ctx (hide/show a segment)\n  \
           ccgotchi petcolor <c>              auto|orange|pink|red|yellow|green|cyan|blue|purple|white|gray\n  \
           ccgotchi lang <l>                  en|zh|ja|ko (auto-detected from $LANG)\n  \
           ccgotchi statusline                (called by Claude Code / Antigravity CLI; reads JSON on stdin)\n\n\
         Tip: install the ccgotchi tray app for a click-to-configure menu.",
        pets = PETS.join("|")
    );
}

fn parse_targets_arg(arg: Option<&str>) -> Result<Option<Vec<cc::Target>>, String> {
    match arg {
        None => Ok(None),
        Some("all") => Ok(Some(cc::Target::ALL.to_vec())),
        Some(name) => cc::Target::parse_name(name)
            .map(|t| Some(vec![t]))
            .ok_or_else(|| format!("unknown target: {} (options: claude | agy | antigravity | all)", name)),
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    match args.get(1).map(|s| s.as_str()) {
        Some("statusline") => {
            let mut input = String::new();
            let _ = std::io::stdin().read_to_string(&mut input);
            let v: serde_json::Value = serde_json::from_str(&input).unwrap_or(serde_json::json!({}));
            let now = cc::now_unix();
            let data = cc::parse_at(&v, now);
            println!("{}", cc::format_statusline(&data, now));
        }
        Some("setup") => {
            let exe = std::env::current_exe()
                .ok()
                .and_then(|p| p.to_str().map(String::from))
                .unwrap_or_else(|| "ccgotchi".to_string());
            let targets = match parse_targets_arg(args.get(2).map(|s| s.as_str())) {
                Ok(Some(ts)) => {
                    for &t in &ts {
                        cc::install_statusline_for(t, &exe);
                    }
                    ts
                }
                Ok(None) => cc::install_detected_statuslines(&exe),
                Err(msg) => {
                    eprintln!("{msg}");
                    std::process::exit(1);
                }
            };
            for t in &targets {
                println!(
                    "✅ Installed ccgotchi for {} ({})",
                    t.display_name(),
                    t.settings_path().display()
                );
            }
            println!("   Open a new session (or wait a second) to see it.");
        }
        Some("restore") => {
            let targets = match parse_targets_arg(args.get(2).map(|s| s.as_str())) {
                Ok(Some(ts)) => {
                    for &t in &ts {
                        cc::restore_statusline_for(t);
                    }
                    ts
                }
                Ok(None) => cc::restore_all_statuslines(),
                Err(msg) => {
                    eprintln!("{msg}");
                    std::process::exit(1);
                }
            };
            for t in &targets {
                println!(
                    "✅ Restored previous statusLine for {} ({})",
                    t.display_name(),
                    t.settings_path().display()
                );
            }
        }
        Some("config") | Some("doctor") => print_config(),
        Some("pet") => match args.get(2).map(|s| s.as_str()) {
            Some(name) => {
                cc::set_pet(name);
                println!("pet = {}", name);
            }
            None => println!("pet = {} (options: {})", cc::get_pet(), PETS.join("|")),
        },
        Some("shiny") => match args.get(2).map(|s| s.as_str()) {
            Some(v @ ("on" | "off")) => {
                cc::set_pet_shiny(v == "on");
                println!("shiny = {}", v);
            }
            _ => println!(
                "shiny = {} (usage: shiny on|off)",
                if cc::get_pet_shiny() { "on" } else { "off" }
            ),
        },
        Some("barstyle") => match args.get(2).map(|s| s.as_str()) {
            Some(s) => {
                cc::set_bar_style(s);
                println!("barstyle = {}", s);
            }
            None => println!(
                "barstyle = {} (options: dots|block|shade|square|slant|battery)",
                cc::get_bar_style()
            ),
        },
        Some("barcolor") => match args.get(2).map(|s| s.as_str()) {
            Some(c) => {
                cc::set_bar_color(c);
                println!("barcolor = {}", c);
            }
            None => println!("barcolor = {} (options: auto|mono)", cc::get_bar_color()),
        },
        Some("resetfmt") => match args.get(2).map(|s| s.as_str()) {
            Some(f) => {
                cc::set_reset_fmt(f);
                println!("resetfmt = {}", f);
            }
            None => println!(
                "resetfmt = {} (options: eta|arrow|paren|cn|off)",
                cc::get_reset_fmt()
            ),
        },
        Some("modelline") => match args.get(2).map(|s| s.as_str()) {
            Some(v @ ("inline" | "top")) => {
                cc::set_modelline(v);
                println!("modelline = {}", v);
            }
            _ => println!(
                "modelline = {} (options: inline | top)",
                cc::get_modelline()
            ),
        },
        Some("show") => match (args.get(2).map(|s| s.as_str()), args.get(3).map(|s| s.as_str())) {
            (Some(seg), Some(v @ ("on" | "off"))) if SEGS.contains(&seg) => {
                cc::set_show(seg, v == "on");
                println!("show {} = {}", seg, v);
            }
            _ => println!("usage: show <{}> on|off", SEGS.join("|")),
        },
        Some("petcolor") => match args.get(2).map(|s| s.as_str()) {
            Some(c) => {
                cc::set_pet_color(c);
                println!("petcolor = {}", c);
            }
            None => println!(
                "petcolor = {} (auto|orange|pink|red|yellow|green|cyan|blue|purple|white|gray)",
                cc::get_pet_color()
            ),
        },
        Some("lang") => match args.get(2).map(|s| s.as_str()) {
            Some(l) => {
                cc::set_lang(l);
                println!("lang = {}", l);
            }
            None => println!(
                "lang = {} (built-in: en|zh|ja|ko; auto-detected from $LANG if unset)",
                cc::get_lang()
            ),
        },
        Some("-h") | Some("--help") | Some("help") | None => help(),
        Some(other) => {
            eprintln!("unknown command: {}\n", other);
            help();
        }
    }
}

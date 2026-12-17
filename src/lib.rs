//! ccgotchi — a Claude Code & Antigravity CLI statusline with usage progress
//! bars and an animated ASCII pet (a Tamagotchi for your terminal).
//!
//! Pure stdin -> stdout: Claude Code or Antigravity CLI pipes its statusLine
//! JSON on stdin, and we print one (multi-)line: 5h / weekly / context progress
//! bars plus an ASCII pet whose health = how much quota you have left. No
//! hardware, no daemon.

use std::fs;
use std::path::{Path, PathBuf};

// ---------- paths & config ----------

pub fn home_dir() -> PathBuf {
    for var in ["HOME", "USERPROFILE"] {
        if let Ok(h) = std::env::var(var) {
            if !h.is_empty() {
                return PathBuf::from(h);
            }
        }
    }
    PathBuf::from(".")
}

/// Config directory: `$XDG_CONFIG_HOME/ccgotchi` or `~/.config/ccgotchi`.
pub fn base_dir() -> PathBuf {
    if let Ok(x) = std::env::var("XDG_CONFIG_HOME") {
        if !x.is_empty() {
            return PathBuf::from(x).join("ccgotchi");
        }
    }
    home_dir().join(".config").join("ccgotchi")
}

fn read_cfg(name: &str, default: &str) -> String {
    fs::read_to_string(base_dir().join(name))
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| default.to_string())
}

fn write_cfg(name: &str, val: &str) {
    let _ = fs::create_dir_all(base_dir());
    let _ = fs::write(base_dir().join(name), val.trim());
}

pub fn get_bar_style() -> String {
    read_cfg("bar_style", "dots")
}
pub fn set_bar_style(v: &str) {
    write_cfg("bar_style", v)
}
pub fn get_bar_color() -> String {
    read_cfg("bar_color", "auto")
}
pub fn set_bar_color(v: &str) {
    write_cfg("bar_color", v)
}
pub fn get_reset_fmt() -> String {
    read_cfg("reset_fmt", "eta")
}
pub fn set_reset_fmt(v: &str) {
    write_cfg("reset_fmt", v)
}
/// Model-name placement: "inline" (leftmost segment) or "top" (its own line
/// above the bars — better for long names like "Opus 4.8 (1M context)").
pub fn get_modelline() -> String {
    read_cfg("modelline", "inline")
}
pub fn set_modelline(v: &str) {
    write_cfg("modelline", v)
}
/// Per-segment visibility. `seg` ∈ model | 5h | 7d | ctx (each default on).
pub fn get_show(seg: &str) -> bool {
    read_cfg(&format!("show_{seg}"), "on") == "on"
}
pub fn set_show(seg: &str, on: bool) {
    write_cfg(&format!("show_{seg}"), if on { "on" } else { "off" })
}
/// Pet colour: "auto" (by health) or a preset name (orange/pink/blue/…).
pub fn get_pet_color() -> String {
    read_cfg("pet_color", "auto")
}
pub fn set_pet_color(v: &str) {
    write_cfg("pet_color", v)
}
pub fn get_pet() -> String {
    read_cfg("pet", "cat")
}
pub fn set_pet(v: &str) {
    write_cfg("pet", v)
}
pub fn get_pet_shiny() -> bool {
    read_cfg("pet_shiny", "off") == "on"
}
pub fn set_pet_shiny(on: bool) {
    write_cfg("pet_shiny", if on { "on" } else { "off" })
}

/// UI language. Explicit config wins, else auto-detected from the locale, else `en`.
pub fn get_lang() -> String {
    fs::read_to_string(base_dir().join("lang"))
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(detect_lang)
}
pub fn set_lang(v: &str) {
    write_cfg("lang", v)
}

/// Detect the UI language. The first source that's *present* decides — so an
/// explicit `$LC_ALL` / `$LC_MESSAGES` / `$LANG` wins (POSIX-style), resolving
/// to `en` as well, not just zh/ja/ko. Otherwise the OS locale, which is what
/// GUI apps launched from Finder/Explorer get (they don't inherit shell env)
/// and what Windows uses (where `$LANG` is usually unset).
fn detect_lang() -> String {
    fn lang_of(tag: &str) -> &'static str {
        let t = tag.to_lowercase();
        if t.starts_with("zh") {
            "zh"
        } else if t.starts_with("ja") {
            "ja"
        } else if t.starts_with("ko") {
            "ko"
        } else {
            "en"
        }
    }
    for var in ["LC_ALL", "LC_MESSAGES", "LANG"] {
        if let Ok(v) = std::env::var(var) {
            if !v.is_empty() {
                return lang_of(&v).to_string();
            }
        }
    }
    sys_locale::get_locale()
        .map(|l| lang_of(&l).to_string())
        .unwrap_or_else(|| "en".to_string())
}

/// Segment labels (five-hour, seven-day, context) per language.
/// To add a language, add a match arm — that's the whole localization surface.
fn labels(lang: &str) -> (&'static str, &'static str, &'static str) {
    match lang {
        "zh" => ("5h", "周", "上下文"),
        "ja" => ("5h", "週", "文脈"),
        "ko" => ("5h", "주", "컨텍스트"),
        _ => ("5h", "7d", "ctx"), // en (default)
    }
}

pub fn now_unix() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

// ---------- progress bars ----------

/// Bar fill color by usage: <50% green, 50-80% yellow, >=80% red.
fn quota_color(pct: f64) -> &'static str {
    if pct >= 80.0 {
        "\x1b[31m"
    } else if pct >= 50.0 {
        "\x1b[33m"
    } else {
        "\x1b[32m"
    }
}

/// style -> (filled, empty, left wall, right wall)
fn bar_glyphs(style: &str) -> (&'static str, &'static str, &'static str, &'static str) {
    match style {
        "block" => ("█", "░", "", ""),
        "shade" => ("█", "▒", "", ""),
        "square" => ("▮", "▯", "", ""),
        "slant" => ("▰", "▱", "", ""),
        "battery" => ("█", "░", "▕", "▏"),
        _ => ("●", "○", "", ""), // dots (default)
    }
}

pub fn quota_bar(pct: f64, width: usize) -> String {
    quota_bar_full(pct, width, &get_bar_style(), &get_bar_color())
}

/// Explicit style, color fixed to "auto" (handy for tests).
pub fn quota_bar_styled(pct: f64, width: usize, style: &str) -> String {
    quota_bar_full(pct, width, style, "auto")
}

/// Render a bar. `color == "mono"` => filled part is not colored by usage.
pub fn quota_bar_full(pct: f64, width: usize, style: &str, color: &str) -> String {
    let p = pct.clamp(0.0, 100.0);
    let filled = (((p / 100.0) * width as f64).round() as usize).min(width);
    let empty = width - filled;
    let (f, e, lw, rw) = bar_glyphs(style);
    let fill_col = if color == "mono" { "" } else { quota_color(p) };
    format!(
        "{}{}{}\x1b[0m\x1b[2m{}\x1b[0m{}",
        lw,
        fill_col,
        f.repeat(filled),
        e.repeat(empty),
        rw,
    )
}

// ---------- reset countdown ----------

/// Compact "time until reset": `3d2h` / `2h30m` / `15m` / `<1m`.
pub fn fmt_eta(secs: i64) -> String {
    if secs <= 0 {
        return "0m".to_string();
    }
    if secs < 60 {
        return "<1m".to_string();
    }
    let d = secs / 86400;
    let h = (secs % 86400) / 3600;
    let m = (secs % 3600) / 60;
    if d > 0 {
        if h > 0 {
            format!("{}d{}h", d, h)
        } else {
            format!("{}d", d)
        }
    } else if h > 0 {
        if m > 0 {
            format!("{}h{}m", h, m)
        } else {
            format!("{}h", h)
        }
    } else {
        format!("{}m", m)
    }
}

/// eta=15m / arrow=↻15m / paren=(15m) / cn=余15m / off=hidden
fn render_reset(fmt: &str, secs: i64) -> String {
    if fmt == "off" {
        return String::new();
    }
    let t = fmt_eta(secs);
    match fmt {
        "arrow" => format!("↻{}", t),
        "paren" => format!("({})", t),
        "cn" => format!("余{}", t),
        _ => t,
    }
}

// ---------- data ----------

/// The usage windows the statusline shows. Rate-limit fields are `None` on API
/// (pay-as-you-go) usage, which has no 5h/weekly windows.
#[derive(Default, Debug, Clone)]
pub struct StatusData {
    pub five: Option<f64>,
    pub five_reset: u64,
    pub seven: Option<f64>,
    pub seven_reset: u64,
    pub ctx_pct: Option<f64>,
    /// Model display name (e.g. "Opus 4.8", "Gemini 4 Neon (XHigh)"); shown as the leftmost segment.
    pub model: Option<String>,
    /// Live terminal width reported in the stdin payload (Antigravity CLI `terminal_width`).
    pub terminal_width: Option<usize>,
}

/// Howard Hinnant's civil-date-to-days algorithm (days since 1970-01-01).
fn days_from_civil(year: i64, month: u32, day: u32) -> i64 {
    let y = if month <= 2 { year - 1 } else { year };
    let era = y.div_euclid(400);
    let yoe = y.rem_euclid(400) as u64;
    let m = month as u64;
    let d = day as u64;
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe as i64 - 719468
}

/// Parse an RFC 3339 timestamp (e.g. `2026-07-06T07:50:32Z` or with fractional
/// seconds / numeric timezone offset) into Unix seconds.
pub fn parse_rfc3339_unix(s: &str) -> Option<u64> {
    let s = s.trim();
    let b = s.as_bytes();
    if b.len() < 20 {
        return None;
    }
    if b[4] != b'-'
        || b[7] != b'-'
        || !matches!(b[10], b'T' | b't' | b' ')
        || b[13] != b':'
        || b[16] != b':'
    {
        return None;
    }
    let year: i64 = s.get(0..4)?.parse().ok()?;
    let month: u32 = s.get(5..7)?.parse().ok()?;
    let day: u32 = s.get(8..10)?.parse().ok()?;
    let hour: u32 = s.get(11..13)?.parse().ok()?;
    let min: u32 = s.get(14..16)?.parse().ok()?;
    let sec_raw: u32 = s.get(17..19)?.parse().ok()?;
    if !(1..=12).contains(&month)
        || !(1..=31).contains(&day)
        || hour > 23
        || min > 59
        || sec_raw > 60
    {
        return None;
    }
    let sec = sec_raw.min(59);

    let mut rest = s.get(19..)?;
    if let Some(after_dot) = rest.strip_prefix('.') {
        let digits = after_dot.bytes().take_while(|c| c.is_ascii_digit()).count();
        if digits == 0 {
            return None;
        }
        rest = &after_dot[digits..];
    }

    let tz_offset: i64 = if rest.eq_ignore_ascii_case("z") {
        0
    } else if rest.starts_with('+') || rest.starts_with('-') {
        let sign: i64 = if rest.starts_with('+') { 1 } else { -1 };
        let tz = &rest[1..];
        let (oh, om): (i64, i64) = if tz.len() == 5 && tz.as_bytes()[2] == b':' {
            (tz[0..2].parse().ok()?, tz[3..5].parse().ok()?)
        } else if tz.len() == 4 {
            (tz[0..2].parse().ok()?, tz[2..4].parse().ok()?)
        } else {
            return None;
        };
        if oh > 23 || om > 59 {
            return None;
        }
        sign * (oh * 3600 + om * 60)
    } else {
        return None;
    };

    let days = days_from_civil(year, month, day);
    let secs = days
        .checked_mul(86_400)?
        .checked_add((hour * 3600 + min * 60 + sec) as i64)?
        .checked_sub(tz_offset)?;
    u64::try_from(secs).ok()
}

fn is_third_party_model(model: Option<&str>) -> bool {
    let Some(m) = model else {
        return false;
    };
    let l = m.to_lowercase();
    l.contains("claude")
        || l.contains("opus")
        || l.contains("sonnet")
        || l.contains("haiku")
        || l.contains("gpt")
        || l.contains("openai")
        || l.starts_with("o1")
        || l.starts_with("o3")
        || l.starts_with("o4")
}

fn bucket_matches_group(key_lower: &str, third_party: bool) -> bool {
    if third_party {
        key_lower.contains("3p") || key_lower.contains("claude") || key_lower.contains("gpt")
    } else {
        key_lower.contains("gemini")
    }
}

/// Extract (five, five_reset, seven, seven_reset) from Antigravity CLI's
/// `quota` object (e.g. `gemini-5h`, `gemini-weekly`, `3p-5h`, `3p-weekly`).
fn parse_antigravity_quota(
    quota: &serde_json::Map<String, serde_json::Value>,
    model: Option<&str>,
    now: u64,
) -> (Option<f64>, u64, Option<f64>, u64) {
    let has_model = model.is_some();
    let third_party = is_third_party_model(model);
    // (matches_active_model_group, used_pct, reset_at)
    let mut best_five: Option<(bool, f64, u64)> = None;
    let mut best_seven: Option<(bool, f64, u64)> = None;

    let consider = |slot: &mut Option<(bool, f64, u64)>, cand: (bool, f64, u64)| {
        let replace = match *slot {
            None => true,
            Some((cur_m, cur_u, _)) => (cand.0 && !cur_m) || (cand.0 == cur_m && cand.1 > cur_u),
        };
        if replace {
            *slot = Some(cand);
        }
    };

    for (key, val) in quota {
        if val.get("disabled").and_then(|x| x.as_bool()) == Some(true) {
            continue;
        }
        let Some(rem) = val.get("remaining_fraction").and_then(|x| x.as_f64()) else {
            continue;
        };
        let used = (1.0 - rem.clamp(0.0, 1.0)) * 100.0;
        let reset_at = val
            .get("reset_in_seconds")
            .and_then(|x| x.as_i64())
            .filter(|&s| s > 0)
            .map(|s| now.saturating_add(s as u64))
            .or_else(|| {
                val.get("reset_time")
                    .and_then(|x| x.as_str())
                    .and_then(parse_rfc3339_unix)
            })
            .unwrap_or(0);

        let kl = key.to_lowercase();
        let matched = has_model && bucket_matches_group(&kl, third_party);
        let is_five = kl.contains("5h") || kl.contains("five_hour") || kl.contains("five-hour");
        let is_seven = kl.contains("weekly")
            || kl.contains("7d")
            || kl.contains("seven_day")
            || kl.contains("seven-day")
            || kl.contains("week");

        if is_five {
            consider(&mut best_five, (matched, used, reset_at));
        } else if is_seven {
            consider(&mut best_seven, (matched, used, reset_at));
        } else {
            let delta = reset_at.saturating_sub(now);
            if delta > 0 && delta <= 6 * 3600 {
                consider(&mut best_five, (matched, used, reset_at));
            } else {
                consider(&mut best_seven, (matched, used, reset_at));
            }
        }
    }

    (
        best_five.map(|x| x.1),
        best_five.map(|x| x.2).unwrap_or(0),
        best_seven.map(|x| x.1),
        best_seven.map(|x| x.2).unwrap_or(0),
    )
}

/// Parse Claude Code or Antigravity CLI statusLine JSON into a [`StatusData`].
pub fn parse(v: &serde_json::Value) -> StatusData {
    parse_at(v, now_unix())
}

/// Same as [`parse`] with an explicit `now` Unix timestamp (deterministic for
/// converting relative `reset_in_seconds` fields and unit tests).
pub fn parse_at(v: &serde_json::Value, now: u64) -> StatusData {
    // Prefer the friendly display name (e.g. "Opus 4.8", "Gemini 4 Neon (XHigh)"); fall back to id.
    let model = v.get("model").and_then(|m| {
        m.get("display_name")
            .and_then(|x| x.as_str())
            .filter(|s| !s.is_empty())
            .or_else(|| m.get("id").and_then(|x| x.as_str()).filter(|s| !s.is_empty()))
            .map(|s| s.to_string())
    });

    // Claude Code: rate_limits.{five_hour, seven_day}
    let rl = v.get("rate_limits");
    let f5 = rl.and_then(|r| r.get("five_hour"));
    let mut five = f5
        .and_then(|x| x.get("used_percentage"))
        .and_then(|x| x.as_f64());
    let mut five_reset = f5
        .and_then(|x| x.get("resets_at"))
        .and_then(|x| x.as_u64())
        .unwrap_or(0);
    let s7 = rl.and_then(|r| r.get("seven_day"));
    let mut seven = s7
        .and_then(|x| x.get("used_percentage"))
        .and_then(|x| x.as_f64());
    let mut seven_reset = s7
        .and_then(|x| x.get("resets_at"))
        .and_then(|x| x.as_u64())
        .unwrap_or(0);

    // Antigravity CLI: quota.{gemini-5h, gemini-weekly, 3p-5h, 3p-weekly, ...}
    if five.is_none() && seven.is_none() {
        if let Some(quota) = v.get("quota").and_then(|q| q.as_object()) {
            let (q5, q5r, q7, q7r) = parse_antigravity_quota(quota, model.as_deref(), now);
            five = q5;
            five_reset = q5r;
            seven = q7;
            seven_reset = q7r;
        }
    }

    let ctx_pct = v.get("context_window").and_then(|c| {
        c.get("used_percentage")
            .and_then(|x| x.as_f64())
            .or_else(|| {
                c.get("remaining_percentage")
                    .and_then(|x| x.as_f64())
                    .map(|r| (100.0 - r).clamp(0.0, 100.0))
            })
    });

    let terminal_width = v
        .get("terminal_width")
        .and_then(|x| x.as_u64())
        .and_then(|n| usize::try_from(n).ok())
        .filter(|c| *c > 0);

    StatusData {
        five,
        five_reset,
        seven,
        seven_reset,
        ctx_pct,
        model,
        terminal_width,
    }
}

// ---------- the pet ----------

/// Safety gap (columns) kept to the right of the pet so it isn't clipped at the
/// last column / by the renderer's built-in left padding.
const PET_RIGHT_GAP: usize = 4;

/// Per-render animation counter (persisted), so the pet visibly moves.
pub fn next_anim_frame() -> u64 {
    let p = base_dir().join("anim_frame");
    let cur = fs::read_to_string(&p)
        .ok()
        .and_then(|s| s.trim().parse::<u64>().ok())
        .unwrap_or(0);
    let next = cur.wrapping_add(1);
    let _ = fs::create_dir_all(base_dir());
    let _ = fs::write(&p, next.to_string());
    next
}

/// (eyes, mouth) by health + frame. 4-frame loop = blink / open mouth / wiggle.
fn pet_frames(health: f64, frame: usize) -> (&'static str, &'static str) {
    let f = frame % 4;
    let (eyes, mouth): ([&str; 4], [&str; 4]) = if health >= 60.0 {
        (["^.^", "^o^", "-.-", "^o^"], [" > ^ <", " > w <", " > ^ <", " > w <"])
    } else if health >= 30.0 {
        (["o.o", "o.O", "O.o", "o.o"], [" > ^ <", " > o <", " > ^ <", " > o <"])
    } else if health >= 10.0 {
        (["T.T", "T_T", "T.T", ";_;"], [" > _ <", " > ~ <", " > _ <", " > ~ <"])
    } else {
        (["x.x", "X.X", "x.x", "+_+"], [" > _ <", " > . <", " > _ <", " > . <"])
    };
    (eyes[f], mouth[f])
}

/// ASCII art per species — variable height (most 3 lines; a few need 4 for the
/// signature feature). `eyes` is the animated face; `mouth` is the cat's bottom.
fn pet_art(animal: &str, eyes: &str, mouth: &str) -> Vec<String> {
    let s = |x: &str| x.to_string();
    match animal {
        "chonk" => vec![s(" /\\_/\\"), format!("( {}  )", eyes), s("(______)")],
        "rabbit" => vec![s("(\\_/)"), format!("({})", eyes), s("(\")_(\")")],
        "goose" => vec![s(" ,_"), format!("({})>", eyes), s(" <__>")],
        "owl" => vec![s(",_,_,"), format!("({})", eyes), s(" v v")],
        "penguin" => vec![s("  _"), format!("({})", eyes), s("<(_)>")],
        "turtle" => vec![s("  __"), format!("({})>", eyes), s(" m  m")],
        "dragon" => vec![s("\\/\\/"), format!("({})~", eyes), s(" >v<")],
        "ghost" => vec![s(" .--."), format!("({})", eyes), s(" ^v^v")],
        "robot" => vec![s(" _^_"), format!("[{}]", eyes), s(" |_|")],
        "blob" => vec![s("  __"), format!("({})", eyes), s(" \\__/")],
        "cactus" => vec![s(" J|L"), format!("({})", eyes), s("[___]")],
        // ---- 4-line species (signature feature needs the extra row) ----
        "duck" => vec![s("  __"), format!("({})", eyes), s(" <==>"), s("  ~~")],
        "snail" => vec![s(" 6 6"), format!("({})", eyes), s(" (@@@)"), s("~~~~~~")],
        "octopus" => vec![s(" ,---."), format!("( {} )", eyes), s(" }}}}}"), s(" }} }}")],
        "axolotl" => vec![s("\\v/ \\v/"), format!("( {} )", eyes), s("  \\_/"), s("   >")],
        "mushroom" => vec![s(" .-~-."), s("(_____)"), format!("( {} )", eyes), s("  |_|")],
        "capybara" => vec![s(" c   c"), format!("( {} )", eyes), s("(_____)"), s(" u   u")],
        // cat (default, pointy ears) — bottom line uses the animated mouth
        _ => vec![s(" /\\_/\\"), format!("( {} )", eyes), mouth.to_string()],
    }
}

/// Named pet colours -> RGB. "auto" (and any unknown) returns None so the
/// caller falls back to health-based / mono colouring.
fn pet_color_rgb(name: &str) -> Option<(u8, u8, u8)> {
    Some(match name {
        "orange" => (245, 159, 67),
        "pink" => (255, 126, 182),
        "red" => (248, 81, 73),
        "yellow" => (247, 227, 89),
        "green" => (63, 185, 80),
        "cyan" => (57, 197, 207),
        "blue" => (88, 166, 255),
        "purple" => (163, 113, 247),
        "white" => (230, 237, 243),
        "gray" => (139, 148, 158),
        _ => return None, // "auto"
    })
}

/// Smooth rainbow via phase-shifted sines; `p` is position + frame offset.
fn rainbow_rgb(p: usize) -> (u8, u8, u8) {
    let t = p as f64 * 0.55;
    let f = |phase: f64| ((t + phase).sin() * 127.0 + 128.0) as u8;
    (f(0.0), f(2.094_395), f(4.188_790)) // +120° / +240°
}

/// Colour each non-space char of a line with a flowing rainbow (the "shiny" pet).
fn rainbow_paint(s: &str, offset: usize) -> String {
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if c == ' ' {
            out.push(' ');
            continue;
        }
        let (r, g, b) = rainbow_rgb(i + offset);
        out.push_str(&format!("\x1b[38;2;{};{};{}m{}", r, g, b, c));
    }
    out.push_str("\x1b[0m");
    out
}

/// Approximate terminal display width (strip ANSI; CJK/emoji count as 2).
/// Used to right-align the pet's head onto the usage line.
fn display_width(s: &str) -> usize {
    let mut w = 0usize;
    let mut chars = s.chars();
    while let Some(c) = chars.next() {
        if c == '\x1b' {
            for c2 in chars.by_ref() {
                if c2 == 'm' {
                    break;
                }
            }
            continue;
        }
        let u = c as u32;
        let wide = (0x1100..=0x115F).contains(&u)
            || (0x2E80..=0xA4CF).contains(&u)
            || (0xAC00..=0xD7A3).contains(&u)
            || (0xF900..=0xFAFF).contains(&u)
            || (0xFE30..=0xFE4F).contains(&u)
            || (0xFF00..=0xFF60).contains(&u)
            || (0xFFE0..=0xFFE6).contains(&u)
            || (0x1F000..=0x1FAFF).contains(&u)
            || (0x2600..=0x27BF).contains(&u);
        w += if wide { 2 } else { 1 };
    }
    w
}

// ---------- the statusline ----------

/// Render the statusline, reading all options from config and terminal width
/// from the payload's `terminal_width` (Antigravity CLI) or `$COLUMNS` (Claude
/// Code sets it; v2.1.153+). Hidden segments are filtered out here by nulling
/// their data.
pub fn format_statusline(d: &StatusData, now: u64) -> String {
    let columns = d
        .terminal_width
        .filter(|c| *c > 0)
        .or_else(|| {
            std::env::var("COLUMNS")
                .ok()
                .and_then(|s| s.parse::<usize>().ok())
                .filter(|c| *c > 0)
        })
        .unwrap_or(80);
    let frame = next_anim_frame() as usize;
    // apply per-segment visibility by nulling hidden fields
    let mut shown = StatusData {
        five: if get_show("5h") { d.five } else { None },
        seven: if get_show("7d") { d.seven } else { None },
        ctx_pct: if get_show("ctx") { d.ctx_pct } else { None },
        model: if get_show("model") { d.model.clone() } else { None },
        ..*d
    };
    // "top": pull the model out of the inline row and render it on its own line
    // above (keeps long names like "Opus 4.8 (1M context)" from crowding the bars).
    let model_line = if get_modelline() == "top" {
        shown.model.take()
    } else {
        None
    };
    let body = format_statusline_cfg(
        &shown,
        now,
        &get_bar_style(),
        &get_bar_color(),
        &get_reset_fmt(),
        &get_pet(),
        columns,
        frame,
        get_pet_shiny(),
        &get_lang(),
        &get_pet_color(),
    );
    match model_line {
        Some(m) => format!("\x1b[1m{}\x1b[0m\n{}", m, body),
        None => body,
    }
}

/// Same as [`format_statusline`] but every option is explicit (for testing).
/// Segment visibility is expressed by which `d` fields are `Some`.
/// `pet`: off | cat | rabbit | …  `pet_color`: auto | orange | pink | …
#[allow(clippy::too_many_arguments)]
pub fn format_statusline_cfg(
    d: &StatusData,
    now: u64,
    style: &str,
    color: &str,
    reset_fmt: &str,
    pet: &str,
    columns: usize,
    frame: usize,
    shiny: bool,
    lang: &str,
    pet_color: &str,
) -> String {
    const W: usize = 10;
    let (label_5h, label_7d, label_ctx) = labels(lang);
    let quota_seg = |label: &str, pct: f64, reset: u64| -> String {
        let mut s = format!("{} {} {:.0}%", label, quota_bar_full(pct, W, style, color), pct);
        if reset > now {
            let r = render_reset(reset_fmt, (reset - now) as i64);
            if !r.is_empty() {
                s.push_str(&format!(" \x1b[2m{}\x1b[0m", r)); // dim reset
            }
        }
        s
    };

    let mut parts: Vec<String> = Vec::new();
    if let Some(m) = &d.model {
        parts.push(format!("\x1b[1m{}\x1b[0m", m)); // model name (bold), leftmost
    }
    if let Some(p) = d.five {
        parts.push(quota_seg(label_5h, p, d.five_reset));
    }
    if let Some(p) = d.seven {
        parts.push(quota_seg(label_7d, p, d.seven_reset));
    }
    if let Some(p) = d.ctx_pct {
        parts.push(format!("{} {} {:.0}%", label_ctx, quota_bar_full(p, W, style, color), p));
    }

    let mut line = if parts.is_empty() {
        "ccgotchi".to_string()
    } else {
        parts.join("  \x1b[2m·\x1b[0m  ") // dim separator
    };

    // Pet: head merges onto the usage line (right side), body two lines below.
    // health = 100 - the most-used window; burn quota and the pet gets sick.
    if pet != "off" {
        let stress = [d.five, d.seven, d.ctx_pct]
            .into_iter()
            .flatten()
            .fold(0.0_f64, f64::max);
        let health = (100.0 - stress).clamp(0.0, 100.0);
        let (eyes, mouth) = pet_frames(health, frame);
        let art = pet_art(pet, eyes, mouth);
        let block_w = art.iter().map(|l| l.chars().count()).max().unwrap_or(0);
        let indent = columns.saturating_sub(block_w + PET_RIGHT_GAP);
        let paint = |s: &str, row: usize| -> String {
            if shiny {
                rainbow_paint(s, frame + row * 2)
            } else if let Some((r, g, b)) = pet_color_rgb(pet_color) {
                format!("\x1b[38;2;{};{};{}m{}\x1b[0m", r, g, b, s) // custom color
            } else if color == "mono" {
                s.to_string()
            } else {
                format!("{}{}\x1b[0m", quota_color(stress), s) // auto: by health
            }
        };
        // Pad with braille-blank U+2800 (not whitespace, survives the renderer's
        // leading-whitespace trim) so right-alignment actually sticks.
        let usage_w = display_width(&line);
        line.push_str(&"\u{2800}".repeat(indent.saturating_sub(usage_w)));
        line.push_str(&paint(&art[0], 0));
        let body_pad = "\u{2800}".repeat(indent);
        for (i, l) in art[1..].iter().enumerate() {
            line.push('\n');
            line.push_str(&body_pad);
            line.push_str(&paint(l, i + 1));
        }
    }
    line
}

// ---------- settings.json integration (Claude Code & Antigravity CLI) ----------

/// Supported CLI clients whose `settings.json` ccgotchi can wire into.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Target {
    Claude,
    Antigravity,
}

impl Target {
    pub const ALL: [Target; 2] = [Target::Claude, Target::Antigravity];

    pub fn parse_name(s: &str) -> Option<Target> {
        match s.to_lowercase().as_str() {
            "claude" | "claude-code" | "cc" => Some(Target::Claude),
            "antigravity" | "agy" => Some(Target::Antigravity),
            _ => None,
        }
    }

    pub fn id(self) -> &'static str {
        match self {
            Target::Claude => "claude",
            Target::Antigravity => "antigravity",
        }
    }

    pub fn display_name(self) -> &'static str {
        match self {
            Target::Claude => "Claude Code",
            Target::Antigravity => "Antigravity CLI",
        }
    }

    pub fn config_dir(self) -> PathBuf {
        match self {
            Target::Claude => home_dir().join(".claude"),
            Target::Antigravity => home_dir().join(".gemini").join("antigravity-cli"),
        }
    }

    pub fn settings_path(self) -> PathBuf {
        self.config_dir().join("settings.json")
    }

    pub fn backup_path(self) -> PathBuf {
        match self {
            // Keep existing filename for backwards compatibility with earlier installs.
            Target::Claude => base_dir().join("statusLine.backup.json"),
            Target::Antigravity => base_dir().join("antigravity.statusLine.backup.json"),
        }
    }

    /// True if the client's config directory exists on this machine.
    pub fn is_present(self) -> bool {
        self.config_dir().is_dir()
    }

    fn statusline_value(self, cli_path: &str) -> serde_json::Value {
        match self {
            Target::Claude => serde_json::json!({
                "type": "command",
                "command": statusline_command(cli_path),
                "refreshInterval": 1
            }),
            // Antigravity CLI's settings schema has `additionalProperties: false`
            // on `statusLine` and does not accept `refreshInterval`.
            Target::Antigravity => serde_json::json!({
                "type": "command",
                "command": agy_statusline_command(cli_path),
                "enabled": true
            }),
        }
    }
}

pub fn claude_settings_path() -> PathBuf {
    Target::Claude.settings_path()
}

pub fn antigravity_settings_path() -> PathBuf {
    Target::Antigravity.settings_path()
}

/// Targets whose config directories exist on this machine (defaults to Claude
/// Code if neither directory exists yet).
pub fn detected_targets() -> Vec<Target> {
    let found: Vec<Target> = Target::ALL.into_iter().filter(|t| t.is_present()).collect();
    if found.is_empty() {
        vec![Target::Claude]
    } else {
        found
    }
}

fn read_settings_at(p: &Path) -> serde_json::Value {
    fs::read_to_string(p)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_else(|| serde_json::json!({}))
}

fn write_settings_at(p: &Path, v: &serde_json::Value, restrict_perms: bool) {
    if let Some(dir) = p.parent() {
        let _ = fs::create_dir_all(dir);
    }
    if let Ok(mut s) = serde_json::to_string_pretty(v) {
        s.push('\n');
        let _ = fs::write(p, s);
        #[cfg(unix)]
        if restrict_perms {
            use std::os::unix::fs::PermissionsExt;
            let _ = fs::set_permissions(p, fs::Permissions::from_mode(0o600));
        }
        #[cfg(not(unix))]
        let _ = restrict_perms;
    }
}

/// Build the Claude Code statusLine `command` string for the running OS. On
/// Windows, Claude Code runs the command through Git Bash (or PowerShell), and
/// Git Bash treats backslashes as escape chars — a `C:\Users\…` path silently
/// loses its separators and the command fails. So use forward slashes there,
/// and quote only when the path has a space (an unquoted forward-slash path
/// runs in Git Bash, PowerShell and cmd alike, whereas a quoted leading token
/// would not execute under PowerShell).
fn statusline_command(cli_path: &str) -> String {
    statusline_command_for(cli_path, cfg!(windows))
}
fn statusline_command_for(cli_path: &str, windows: bool) -> String {
    if windows {
        let p = cli_path.replace('\\', "/");
        if p.contains(' ') {
            format!("\"{}\" statusline", p)
        } else {
            format!("{} statusline", p)
        }
    } else {
        format!("\"{}\" statusline", cli_path)
    }
}

/// Build the Antigravity CLI statusLine `command` string. Antigravity runs the
/// command via `sh -c` on Unix and `cmd /c` on Windows; `cmd /c` treats
/// unquoted forward slashes as switches, so keep native separators and quote
/// the executable path on all platforms.
fn agy_statusline_command(cli_path: &str) -> String {
    format!("\"{}\" statusline", cli_path)
}

fn is_our_statusline(v: &serde_json::Value) -> bool {
    v.get("command")
        .and_then(|c| c.as_str())
        .map(|c| c.contains("ccgotchi"))
        .unwrap_or(false)
}

fn is_installed_at(p: &Path) -> bool {
    let v = read_settings_at(p);
    let Some(sl) = v.get("statusLine") else {
        return false;
    };
    is_our_statusline(sl) && sl.get("enabled").and_then(|b| b.as_bool()) != Some(false)
}

/// True if ccgotchi is currently configured (and not disabled) for `target`.
pub fn is_installed_for(target: Target) -> bool {
    is_installed_at(&target.settings_path())
}

fn install_statusline_at(target: Target, settings_path: &Path, backup_path: &Path, cli_path: &str) {
    let mut v = read_settings_at(settings_path);
    if let Some(obj) = v.as_object_mut() {
        if let Some(existing) = obj.get("statusLine") {
            // don't clobber a real backup with our own command
            if !backup_path.exists() && !is_our_statusline(existing) {
                if let Some(parent) = backup_path.parent() {
                    let _ = fs::create_dir_all(parent);
                }
                let _ = fs::write(backup_path, existing.to_string());
            }
        }
        obj.insert("statusLine".to_string(), target.statusline_value(cli_path));
    }
    write_settings_at(settings_path, &v, target == Target::Antigravity);
}

fn restore_statusline_at(target: Target, settings_path: &Path, backup_path: &Path) {
    let mut v = read_settings_at(settings_path);
    if let Some(obj) = v.as_object_mut() {
        match fs::read_to_string(backup_path)
            .ok()
            .and_then(|s| serde_json::from_str::<serde_json::Value>(&s).ok())
        {
            Some(orig) => {
                obj.insert("statusLine".to_string(), orig);
            }
            None => {
                obj.remove("statusLine");
            }
        }
    }
    write_settings_at(settings_path, &v, target == Target::Antigravity);
    let _ = fs::remove_file(backup_path);
}

/// Wire `target`'s `statusLine` to `<cli_path> statusline`, backing up any
/// existing non-ccgotchi statusLine once.
pub fn install_statusline_for(target: Target, cli_path: &str) {
    install_statusline_at(target, &target.settings_path(), &target.backup_path(), cli_path);
}

/// Undo [`install_statusline_for`] for `target`.
pub fn restore_statusline_for(target: Target) {
    restore_statusline_at(target, &target.settings_path(), &target.backup_path());
}

/// Wire ccgotchi into every detected CLI on this machine (Claude Code and/or
/// Antigravity CLI). Returns the targets that were configured.
pub fn install_detected_statuslines(cli_path: &str) -> Vec<Target> {
    let targets = detected_targets();
    for &t in &targets {
        install_statusline_for(t, cli_path);
    }
    targets
}

/// Restore every CLI where ccgotchi is installed or has a saved backup.
/// Returns the targets that were restored.
pub fn restore_all_statuslines() -> Vec<Target> {
    let mut targets: Vec<Target> = Target::ALL
        .into_iter()
        .filter(|&t| {
            let v = read_settings_at(&t.settings_path());
            v.get("statusLine").map(is_our_statusline).unwrap_or(false)
                || t.backup_path().exists()
        })
        .collect();
    if targets.is_empty() {
        targets = detected_targets();
    }
    for &t in &targets {
        restore_statusline_for(t);
    }
    targets
}

/// Point Claude Code's statusLine at `<cli_path> statusline` (refreshInterval=1
/// so the pet keeps animating). Backs up any existing statusLine once.
pub fn install_statusline(cli_path: &str) {
    install_statusline_for(Target::Claude, cli_path);
}

/// Undo [`install_statusline`]: restore Claude Code's backed-up statusLine, else remove ours.
pub fn restore_statusline() {
    restore_statusline_for(Target::Claude);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn strip(s: &str) -> String {
        let mut out = String::new();
        let mut chars = s.chars();
        while let Some(c) = chars.next() {
            if c == '\x1b' {
                for c2 in chars.by_ref() {
                    if c2 == 'm' {
                        break;
                    }
                }
            } else {
                out.push(c);
            }
        }
        out
    }

    #[test]
    fn bar_fill() {
        assert_eq!(strip(&quota_bar_styled(0.0, 10, "dots")), "○○○○○○○○○○");
        assert_eq!(strip(&quota_bar_styled(100.0, 10, "dots")), "●●●●●●●●●●");
        assert_eq!(strip(&quota_bar_styled(75.0, 10, "dots")), "●●●●●●●●○○");
        assert_eq!(strip(&quota_bar_styled(40.0, 10, "block")), "████░░░░░░");
        assert_eq!(strip(&quota_bar_styled(40.0, 10, "battery")), "▕████░░░░░░▏");
    }

    #[test]
    fn eta_format() {
        assert_eq!(fmt_eta(-5), "0m");
        assert_eq!(fmt_eta(30), "<1m");
        assert_eq!(fmt_eta(15 * 60), "15m");
        assert_eq!(fmt_eta(2 * 3600 + 30 * 60), "2h30m");
        assert_eq!(fmt_eta(3 * 86400 + 2 * 3600), "3d2h");
    }

    #[test]
    fn segments_render_present_fields() {
        // _cfg renders whatever fields are present; hiding a segment = its field is None.
        let f = |d: &StatusData| {
            strip(&format_statusline_cfg(d, 0, "dots", "auto", "eta", "off", 80, 0, false, "en", "auto"))
        };
        let full = StatusData {
            five: Some(20.0),
            seven: Some(60.0),
            ctx_pct: Some(50.0),
            ..Default::default()
        };
        assert!(f(&full).contains("5h") && f(&full).contains("7d") && f(&full).contains("ctx"));
        // hide ctx
        let no_ctx = StatusData { ctx_pct: None, ..full.clone() };
        assert!(!f(&no_ctx).contains("ctx") && f(&no_ctx).contains("5h"));
        // hide 7d
        let no_7d = StatusData { seven: None, ..full };
        assert!(!f(&no_7d).contains("7d") && f(&no_7d).contains("ctx"));
    }

    #[test]
    fn pet_custom_color() {
        let d = StatusData { five: Some(20.0), ..Default::default() };
        // custom colour emits a truecolor code even when not shiny / mono bars
        let raw = format_statusline_cfg(&d, 0, "dots", "mono", "eta", "cat", 80, 0, false, "en", "orange");
        assert!(raw.contains("\x1b[38;2;245;159;67m"));
        assert!(pet_color_rgb("auto").is_none()); // auto -> health colour
        assert!(pet_color_rgb("blue").is_some());
    }

    #[test]
    fn api_mode_omits_rate_limits() {
        // No rate_limits -> only ctx, no 5h/7d.
        let d = StatusData {
            ctx_pct: Some(40.0),
            ..Default::default()
        };
        let line = strip(&format_statusline_cfg(&d, 0, "dots", "auto", "eta", "off", 80, 0, false, "en", "auto"));
        assert!(line.contains("ctx") && !line.contains("5h") && !line.contains("7d"));
    }

    #[test]
    fn pet_frames_animate() {
        assert_eq!(pet_frames(100.0, 0).0, "^.^");
        assert_eq!(pet_frames(50.0, 0).0, "o.o");
        assert_eq!(pet_frames(20.0, 0).0, "T.T");
        assert_eq!(pet_frames(5.0, 0).0, "x.x");
        assert_ne!(pet_frames(100.0, 0), pet_frames(100.0, 1)); // moves
        assert_eq!(pet_frames(100.0, 0), pet_frames(100.0, 4)); // wraps
        for h in [100.0, 50.0, 20.0, 5.0] {
            for f in 0..4 {
                let (e, m) = pet_frames(h, f);
                assert_eq!(e.chars().count(), 3);
                assert_eq!(m.chars().count(), 6);
            }
        }
    }

    #[test]
    fn pet_merges_onto_usage_line() {
        let d = StatusData {
            five: Some(20.0),
            seven: Some(91.0), // worst -> health 9 -> sick face
            ..Default::default()
        };
        let out = strip(&format_statusline_cfg(&d, 0, "dots", "auto", "eta", "cat", 80, 0, false, "en", "auto"));
        let rows: Vec<&str> = out.lines().collect();
        assert_eq!(rows.len(), 3); // usage+head, then 2 body rows
        assert!(rows[0].contains("5h") && rows[0].contains("/\\_/\\"));
        assert!(rows[1].contains("( x.x )"));
        let off = strip(&format_statusline_cfg(&d, 0, "dots", "auto", "eta", "off", 80, 0, false, "en", "auto"));
        assert_eq!(off.lines().count(), 1);
    }

    #[test]
    fn shiny_is_rainbow() {
        let d = StatusData {
            five: Some(50.0),
            ..Default::default()
        };
        let raw = format_statusline_cfg(&d, 0, "dots", "auto", "eta", "cat", 80, 0, true, "en", "auto");
        assert!(raw.contains("\x1b[38;2;")); // truecolor
        assert_ne!(rainbow_paint("abc", 0), rainbow_paint("abc", 1)); // flows
    }

    #[test]
    fn i18n_labels() {
        let d = StatusData {
            five: Some(10.0),
            seven: Some(20.0),
            ctx_pct: Some(30.0),
            ..Default::default()
        };
        let line = |lang: &str| {
            strip(&format_statusline_cfg(
                &d, 0, "dots", "auto", "eta", "off", 80, 0, false, lang, "auto",
            ))
        };
        assert!(line("en").contains("7d") && line("en").contains("ctx"));
        assert!(line("zh").contains("周") && line("zh").contains("上下文"));
        assert_eq!(labels("ja").1, "週");
        assert_eq!(labels("ko").2, "컨텍스트");
        assert_eq!(labels("xx"), labels("en")); // unknown falls back to en
    }

    #[test]
    fn display_width_basics() {
        assert_eq!(display_width("abc"), 3);
        assert_eq!(display_width("上下文"), 6);
        assert_eq!(display_width("\x1b[32m●\x1b[0m"), 1);
    }

    #[test]
    fn statusline_command_windows_uses_forward_slashes() {
        // Windows: backslashes → forward slashes (Git Bash eats backslashes);
        // no-space path is left unquoted so it runs under bash/PowerShell/cmd.
        assert_eq!(
            statusline_command_for(r"C:\Users\me\ccgotchi\ccgotchi.exe", true),
            "C:/Users/me/ccgotchi/ccgotchi.exe statusline"
        );
        // Windows with a space → quoted forward-slash path.
        assert_eq!(
            statusline_command_for(r"C:\Users\my name\ccgotchi.exe", true),
            "\"C:/Users/my name/ccgotchi.exe\" statusline"
        );
        // Unix: unchanged (always quoted).
        assert_eq!(
            statusline_command_for("/usr/local/bin/ccgotchi", false),
            "\"/usr/local/bin/ccgotchi\" statusline"
        );
    }

    #[test]
    fn model_segment_is_leftmost() {
        let d = StatusData {
            five: Some(20.0),
            model: Some("Opus 4.8".to_string()),
            ..Default::default()
        };
        let line = strip(&format_statusline_cfg(
            &d, 0, "dots", "auto", "eta", "off", 80, 0, false, "en", "auto",
        ));
        assert!(line.trim_start().starts_with("Opus 4.8")); // leftmost, before 5h
        assert!(line.contains("5h"));
        // parse() prefers model.display_name, falls back to model.id
        let by_id = serde_json::json!({ "model": { "id": "claude-opus-4-8" } });
        assert_eq!(parse(&by_id).model.as_deref(), Some("claude-opus-4-8"));
        let by_name = serde_json::json!({ "model": { "id": "x", "display_name": "Opus 4.8" } });
        assert_eq!(parse(&by_name).model.as_deref(), Some("Opus 4.8"));
    }

    #[test]
    fn rfc3339_parsing() {
        assert_eq!(parse_rfc3339_unix("1970-01-01T00:00:00Z"), Some(0));
        assert_eq!(parse_rfc3339_unix("2026-07-06T07:50:32Z"), Some(1_783_324_232));
        assert_eq!(parse_rfc3339_unix("2026-07-06T07:50:32.987Z"), Some(1_783_324_232));
        assert_eq!(parse_rfc3339_unix("2026-07-06T15:50:32+08:00"), Some(1_783_324_232));
        assert_eq!(parse_rfc3339_unix("2026-07-06T03:50:32-04:00"), Some(1_783_324_232));
        assert_eq!(parse_rfc3339_unix("not-a-timestamp"), None);
    }

    #[test]
    fn parse_antigravity_payload_and_group_selection() {
        let now = 1_783_000_000_u64;
        let gemini = serde_json::json!({
            "product": "antigravity",
            "model": {
                "id": "Gemini 4 Neon (XHigh)",
                "display_name": "Gemini 4 Neon (XHigh)",
                "effort": "xhigh"
            },
            "context_window": {
                "context_window_size": 1048576,
                "used_percentage": 14.24,
                "remaining_percentage": 85.76
            },
            "quota": {
                "gemini-5h": {
                    "remaining_fraction": 0.95,
                    "reset_in_seconds": 3600
                },
                "gemini-weekly": {
                    "remaining_fraction": 0.9378,
                    "reset_time": "2026-07-06T07:50:32Z",
                    "reset_in_seconds": 560580
                },
                "3p-5h": {
                    "remaining_fraction": 0.40,
                    "reset_in_seconds": 7200
                },
                "3p-weekly": {
                    "remaining_fraction": 0.30,
                    "reset_in_seconds": 100000
                }
            },
            "terminal_width": 111
        });
        let d = parse_at(&gemini, now);
        assert_eq!(d.model.as_deref(), Some("Gemini 4 Neon (XHigh)"));
        assert_eq!(d.terminal_width, Some(111));
        assert!((d.ctx_pct.unwrap() - 14.24).abs() < 1e-6);
        assert!((d.five.unwrap() - 5.0).abs() < 1e-6);
        assert_eq!(d.five_reset, now + 3600);
        assert!((d.seven.unwrap() - 6.22).abs() < 1e-4);
        assert_eq!(d.seven_reset, now + 560580);

        // Switching to a Claude/GPT model selects the 3p buckets instead of gemini.
        let mut third_party = gemini.clone();
        third_party["model"] = serde_json::json!({
            "id": "Claude Opus 5.5",
            "display_name": "Claude Opus 5.5"
        });
        let d3p = parse_at(&third_party, now);
        assert!((d3p.five.unwrap() - 60.0).abs() < 1e-6);
        assert_eq!(d3p.five_reset, now + 7200);
        assert!((d3p.seven.unwrap() - 70.0).abs() < 1e-6);
        assert_eq!(d3p.seven_reset, now + 100000);
    }

    #[test]
    fn parse_antigravity_edge_cases() {
        let now = 1_783_000_000_u64;
        // Disabled bucket skipped, remaining_amount-only bucket skipped, reset_time fallback,
        // remaining_percentage-only context_window fallback, exhausted 0.0 -> 100%.
        let v = serde_json::json!({
            "product": "antigravity",
            "model": { "id": "Orchestrator (Neon)" },
            "context_window": { "remaining_percentage": 75.5 },
            "quota": {
                "gemini-5h": { "remaining_fraction": 0.0, "reset_time": "2026-07-06T07:50:32Z" },
                "gemini-weekly": { "remaining_fraction": 0.5, "disabled": true },
                "credits": { "remaining_amount": 500 }
            }
        });
        let d = parse_at(&v, now);
        assert_eq!(d.model.as_deref(), Some("Orchestrator (Neon)"));
        assert!((d.ctx_pct.unwrap() - 24.5).abs() < 1e-6);
        assert!((d.five.unwrap() - 100.0).abs() < 1e-6);
        assert_eq!(d.five_reset, 1_783_324_232);
        assert!(d.seven.is_none());
    }

    #[test]
    fn antigravity_install_and_restore_roundtrip() {
        let dir = std::env::temp_dir().join(format!("ccgotchi-agy-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let settings = dir.join("settings.json");
        let backup = dir.join("antigravity.statusLine.backup.json");

        // Pre-existing settings with another statusLine + unrelated key.
        fs::write(
            &settings,
            serde_json::to_string_pretty(&serde_json::json!({
                "colorScheme": "tokyo night",
                "statusLine": {
                    "type": "command",
                    "command": "~/.gemini/antigravity-cli/custom.sh"
                }
            }))
            .unwrap(),
        )
        .unwrap();

        install_statusline_at(Target::Antigravity, &settings, &backup, "/usr/local/bin/ccgotchi");
        assert!(is_installed_at(&settings));
        let v = read_settings_at(&settings);
        assert_eq!(v["colorScheme"], "tokyo night");
        assert_eq!(v["statusLine"]["type"], "command");
        assert_eq!(v["statusLine"]["command"], "\"/usr/local/bin/ccgotchi\" statusline");
        assert_eq!(v["statusLine"]["enabled"], true);
        // Antigravity schema forbids extra properties like refreshInterval.
        assert!(v["statusLine"].get("refreshInterval").is_none());

        // Second install must not overwrite the original backup.
        install_statusline_at(Target::Antigravity, &settings, &backup, "/opt/bin/ccgotchi");
        let bak: serde_json::Value =
            serde_json::from_str(&fs::read_to_string(&backup).unwrap()).unwrap();
        assert_eq!(bak["command"], "~/.gemini/antigravity-cli/custom.sh");

        // Restore brings back the original statusLine and keeps unrelated keys.
        restore_statusline_at(Target::Antigravity, &settings, &backup);
        assert!(!is_installed_at(&settings));
        assert!(!backup.exists());
        let restored = read_settings_at(&settings);
        assert_eq!(restored["colorScheme"], "tokyo night");
        assert_eq!(restored["statusLine"]["command"], "~/.gemini/antigravity-cli/custom.sh");

        let _ = fs::remove_dir_all(&dir);
    }
}

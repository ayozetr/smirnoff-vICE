//! Discord Rich Presence for `svice run --execute`: what the player is doing
//! (on foot, driving, flying, in a cutscene, in a menu), the character and the
//! frame rate, with the generated rate while frame generation runs, plus a
//! Download button that opens the project's page.
//!
//! On unless `LARP_DISCORD=0` (the launcher's Discord Rich Presence switch
//! sets it when turned off). Discord shows "Playing <application name>"; the project's
//! application carries the game's name.
//!
//! - `LARP_DISCORD_HIDE` leaves parts out, a comma list of `activity` (what
//!   the player is doing), `character` and `fps`; the launcher's Discord
//!   switches set it. With all three out only the game and the time show.
//! - `LARP_DISCORD_CLIENT_ID` replaces the project's application id.
//! - `LARP_DISCORD_IMAGE` names a Rich Presence art asset for the large
//!   picture; unset, Discord shows the application's icon.
//! - `LARP_DISCORD_STATUS` is a file to write the activity to instead of
//!   speaking to Discord. Proton has no bridge from Windows pipes to Discord on
//!   Linux, so `linux/run.sh` sets it and `linux/discord_presence.py` passes
//!   the activity on.
//!
//! Without the file, Discord's local IPC is spoken directly (no extra crates):
//! a named pipe `\\.\pipe\discord-ipc-N`, frames of a little-endian `u32`
//! opcode, a little-endian `u32` length and a JSON body. Discord clears the
//! activity when the pipe closes. One worker thread; a missing Discord never
//! touches the title. Discord accepts one activity update per 15 s, so a
//! changed status waits for that.
//!
//! Adapted from VODKA #3994 (in-game presence, by Davery239) and #867 (the
//! launcher switch, by mrsevillator).

use std::io::{self, Read, Write};
use std::path::PathBuf;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

/// The project's Discord application, named after the game. Public, not a secret.
const CLIENT_ID: &str = "1584542792342962239";
const PROJECT: &str = "smirnoff-vICE";
const DOWNLOAD_URL: &str = "https://github.com/ayozetr/smirnoff-vICE";
const RETRY: Duration = Duration::from_secs(15);
const MIN_UPDATE: Duration = Duration::from_secs(15);
const SAMPLE: Duration = Duration::from_secs(5);
const OP_HANDSHAKE: u32 = 0;
const OP_FRAME: u32 = 1;
const OP_CLOSE: u32 = 2;
const OP_PING: u32 = 3;
const OP_PONG: u32 = 4;
const MAX_FRAME: u32 = 1 << 20;

/// What the player is doing, as far as the runtime can tell from the title's state.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Activity {
    Menu,
    Paused,
    OnFoot,
    Driving,
    Boating,
    Flying,
    Passenger,
    Cutscene,
}

impl Activity {
    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::Menu => "In the menus",
            Self::Paused => "Paused",
            Self::OnFoot => "Exploring Leonida on foot",
            Self::Driving => "Cruising Leonida",
            Self::Boating => "Out on the water",
            Self::Flying => "Flying over Leonida",
            Self::Passenger => "Riding shotgun",
            Self::Cutscene => "In a cutscene",
        }
    }
}

/// The playable character's name (see `larp_hle::vehicle::player_character`).
pub(crate) fn character() -> Option<&'static str> {
    use larp_hle::vehicle::Character;
    match larp_hle::vehicle::player_character()? {
        Character::Jason => Some("Jason"),
        Character::Lucia => Some("Lucia"),
    }
}

/// The in-game name of a vehicle, by the joaat hash of its model name.
/// Only models listed in `CAR_NAMES` are known; anything else gets `None` and
/// the status falls back to a generic line.
pub(crate) fn car_name(model_hash: u32) -> Option<&'static str> {
    use std::collections::HashMap;
    use std::sync::OnceLock;
    static MAP: OnceLock<HashMap<u32, String>> = OnceLock::new();
    MAP.get_or_init(|| {
        // The model name is the in-game name: "sultan" -> "Sultan".
        let mut m: HashMap<u32, String> =
            CAR_NAMES.iter().map(|name| (joaat(name), name[..1].to_uppercase() + &name[1..])).collect();
        // The game's own "Make Model" names win over the capitalised guesses.
        for full in GAME_NAMES {
            if let Some((_, model)) = full.split_once(' ') {
                m.insert(joaat(&model.replace(' ', "")), (*full).to_owned());
            }
        }
        m
    })
    .get(&model_hash)
    .map(String::as_str)
}

/// The engine's name hash: Jenkins one-at-a-time over the lower-cased name.
/// "sultan" is 0x39da2754 and "elegy" 0x0bba2261, as read from the game.
pub(crate) fn joaat(name: &str) -> u32 {
    let mut h: u32 = 0;
    for b in name.bytes() {
        h = h.wrapping_add(u32::from(b.to_ascii_lowercase()));
        h = h.wrapping_add(h << 10);
        h ^= h >> 6;
    }
    h = h.wrapping_add(h << 3);
    h ^= h >> 11;
    h.wrapping_add(h << 15)
}

/// Vehicle names as the game lists them in memory ("Make Model", read live on
/// build 1.0.2.1); the model part hashes to the model's hash, which was
/// checked for six of them. Mission and one-off variants are not in the list.
const GAME_NAMES: &[&str] = &[
    "Albany Manana", "Albany Hermes", "Vapid Slamvan", "Albany Emperor", "Albany Primo",
    "Albany Vstr", "Annis Elegy", "Annis Hellion", "BF Arcturus", "BF Bandito", "BF Injection",
    "BF Greta", "BF Allander", "Bravado Bison", "Bravado Bogan", "Bravado Dorado",
    "Bravado Youga", "Canis Mesa", "Canis Crawler", "Canis Kamacho", "Declasse Akane",
    "Declasse Tulip", "Declasse Vamos", "Dinka Blista", "Dinka Sugoi", "Emperor Vectre",
    "Emperor Sultan", "Karin Futo", "Karin Rebel", "Karin Asterope", "Karin Feroci",
    "Karin Intruder", "Karin Vivante", "Obey Animus", "Obey Drafter", "Obey Tailgater",
    "Pfister Neon", "Pfister Comet", "Pfister Astron", "Vapid Hustler", "Vapid Marshall",
    "Vapid Caracara", "Vapid Ganado", "Vapid Montagne", "Vapid Riata", "Vapid Lowline",
    "Vapid Stanier", "Vapid Aleutian", "Vapid Rumpo", "Vapid Shifter", "Vapid Speedo",
    "Willard Grouse", "Willard Lasso",
];

/// Model names (as the game stores them) of the vehicles we can name. Only
/// "sultan" and "elegy" were read from the running game; the rest are model
/// names of the older games, a guess. A model not listed falls back to
/// "an unknown vehicle", and its hash is logged so its name can be added.
const CAR_NAMES: &[&str] = &[
    "sultan", "elegy", "asterope", "emperor", "intruder", "primo", "stanier", "tailgater",
    "banshee", "carbonizzare", "cheetah", "comet", "coquette", "cypher", "futo", "infernus",
    "italigto", "jugular", "schafter", "furia", "tempesta", "zorrusso", "creado", "sabre",
    "buccaneer", "dominator", "gauntlet", "phoenix", "ruiner", "tulip", "vigero", "astron",
    "baller", "dorado", "dubsta", "granger", "jubilee", "landstalker", "riata", "toros",
    "contender", "rebel", "sandking", "yosemite", "caracara", "sadler", "sanchez", "double",
    "pcj", "zombieb", "faggio", "enduro", "buzzard", "maverick", "swift", "seasparrow",
    "supervolito", "dodo", "duster", "mammatus", "shamal", "seashark", "tropic", "speeder",
    "marquis",
];

/// "a Ford Mustang", "an Audi A4".
fn with_article(car: &str) -> String {
    let an = car.chars().next().is_some_and(|c| "AEIOaeio".contains(c));
    format!("{} {car}", if an { "an" } else { "a" })
}

/// The first line: the activity, with the vehicle named when it is known.
pub(crate) fn details_line(act: Activity, model_hash: Option<u32>) -> String {
    // A vehicle we cannot name is usually a mission, police or one-off model.
    let car = model_hash.map(|h| car_name(h).map_or("an unknown vehicle".to_owned(), with_article));
    match (act, car) {
        (Activity::Driving, Some(c)) => format!("Driving {c}"),
        (Activity::Passenger, Some(c)) => format!("Riding in {c}"),
        (Activity::Boating, Some(c)) => format!("Out on the water in {c}"),
        (Activity::Flying, Some(c)) => format!("Flying {c}"),
        _ => act.label().to_owned(),
    }
}

/// The activity the title shows now.
fn activity() -> Activity {
    use larp_hle::vehicle::{self, Seat};
    if !vehicle::in_world() {
        return if vehicle::paused_in_world() { Activity::Paused } else { Activity::Menu };
    }
    if vehicle::is_true_cinematic_camera_active() {
        return Activity::Cutscene;
    }
    match vehicle::seat() {
        Seat::None => Activity::OnFoot,
        Seat::Driver => Activity::Driving,
        Seat::BoatDriver => Activity::Boating,
        Seat::AircraftPilot | Seat::DronePilot => Activity::Flying,
        Seat::Passenger => Activity::Passenger,
    }
}

/// "30 (60) FPS" (rate, then the generated rate) while frame generation runs, else "30 FPS".
pub(crate) fn rate_line(title_fps: f64, generated_each: u32) -> String {
    let base = (title_fps / 5.0).round() as u32 * 5;
    if generated_each == 0 {
        format!("{base} FPS")
    } else {
        let times = 1 + generated_each;
        format!("{base} ({}) FPS", base * times)
    }
}

/// The second line: the character and the frame rate in play ("Jason · 30
/// FPS"), the character alone in menus, else the project's name.
pub(crate) fn state_line(character: Option<&str>, rate: Option<String>) -> String {
    match (character, rate) {
        (Some(c), Some(r)) => format!("{c} · {r}"),
        (Some(c), None) => format!("Playing as {c}"),
        (None, Some(r)) => r,
        (None, None) => PROJECT.to_owned(),
    }
}

/// The two lines with only the parts `show` keeps. With nothing kept, both
/// are empty and Discord shows the game, the time and the button alone.
pub(crate) fn shown_status(show: Show, details: String, character: Option<&str>, rate: Option<String>) -> Status {
    if !show.activity && !show.character && !show.fps {
        return Status { details: String::new(), state: String::new() };
    }
    Status {
        details: if show.activity { details } else { String::new() },
        state: state_line(character.filter(|_| show.character), rate.filter(|_| show.fps)),
    }
}

/// The parts of the status the player chose to show.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Show {
    pub(crate) activity: bool,
    pub(crate) character: bool,
    pub(crate) fps: bool,
}

impl Show {
    /// Everything but the words in `LARP_DISCORD_HIDE` (case and spaces ignored).
    pub(crate) fn from_hide(value: Option<&str>) -> Self {
        let hidden: Vec<String> =
            value.unwrap_or_default().split(',').map(|w| w.trim().to_ascii_lowercase()).collect();
        let shown = |word: &str| !hidden.iter().any(|w| w == word);
        Self { activity: shown("activity"), character: shown("character"), fps: shown("fps") }
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub(crate) struct Status {
    pub(crate) details: String,
    pub(crate) state: String,
}

pub(crate) fn escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

fn clip(s: &str, max: usize) -> String {
    s.chars().take(max).collect()
}

/// The activity object: two lines, the session timer, the optional large
/// picture and the Download button.
pub(crate) fn activity_json(status: &Status, start: u64, image: Option<&str>) -> String {
    let mut a = String::from(r#"{"type":0"#);
    for (key, value) in [("details", &status.details), ("state", &status.state)] {
        let v = clip(value.trim(), 128);
        if v.chars().count() >= 2 {
            a.push_str(&format!(r#","{key}":"{}""#, escape(&v)));
        }
    }
    a.push_str(&format!(r#","timestamps":{{"start":{start}}}"#));
    if let Some(image) = image {
        a.push_str(&format!(
            r#","assets":{{"large_image":"{}","large_text":"{PROJECT} {}"}}"#,
            escape(image),
            env!("CARGO_PKG_VERSION"),
        ));
    }
    a.push_str(&format!(r#","buttons":[{{"label":"Download","url":"{DOWNLOAD_URL}"}}]}}"#));
    a
}

/// One `SET_ACTIVITY` command for Discord's IPC.
pub(crate) fn set_activity(pid: u32, activity: &str, nonce: u64) -> String {
    format!(r#"{{"cmd":"SET_ACTIVITY","args":{{"pid":{pid},"activity":{activity}}},"nonce":"svice-{nonce}"}}"#)
}

pub(crate) fn encode_frame(op: u32, body: &str) -> Vec<u8> {
    let mut f = Vec::with_capacity(8 + body.len());
    f.extend_from_slice(&op.to_le_bytes());
    f.extend_from_slice(&(body.len() as u32).to_le_bytes());
    f.extend_from_slice(body.as_bytes());
    f
}

pub(crate) fn read_frame(pipe: &mut impl Read) -> io::Result<(u32, String)> {
    let mut h = [0u8; 8];
    pipe.read_exact(&mut h)?;
    let op = u32::from_le_bytes(h[..4].try_into().unwrap());
    let len = u32::from_le_bytes(h[4..].try_into().unwrap());
    if len > MAX_FRAME {
        return Err(io::Error::other("oversized frame"));
    }
    let mut body = vec![0u8; len as usize];
    pipe.read_exact(&mut body)?;
    Ok((op, String::from_utf8_lossy(&body).into_owned()))
}

fn write_frame(pipe: &mut impl Write, op: u32, body: &str) -> io::Result<()> {
    pipe.write_all(&encode_frame(op, body))?;
    pipe.flush()
}

#[cfg(windows)]
fn connect() -> Option<std::fs::File> {
    (0..10).find_map(|i| {
        std::fs::OpenOptions::new().read(true).write(true).open(format!(r"\\.\pipe\discord-ipc-{i}")).ok()
    })
}
#[cfg(not(windows))]
fn connect() -> Option<std::fs::File> {
    None
}

/// Whether presence is on: unless `LARP_DISCORD` turns it off.
pub(crate) fn enabled(value: Option<&str>) -> bool {
    !value.is_some_and(|v| matches!(v.trim().to_ascii_lowercase().as_str(), "0" | "off" | "false" | "no"))
}

/// `LARP_DISCORD_CLIENT_ID` when it is a decimal id, else the project's.
pub(crate) fn client_id(value: Option<&str>) -> String {
    match value.map(str::trim) {
        Some(id) if !id.is_empty() && id.bytes().all(|b| b.is_ascii_digit()) => id.to_owned(),
        _ => CLIENT_ID.to_owned(),
    }
}

/// Where the activity goes.
enum Sink {
    /// Discord's local pipe, under this application id.
    Pipe(String),
    /// A file `linux/discord_presence.py` reads.
    File(PathBuf),
}

pub(crate) fn start() {
    if !enabled(std::env::var("LARP_DISCORD").ok().as_deref()) {
        return;
    }
    let image = std::env::var("LARP_DISCORD_IMAGE").ok().map(|v| v.trim().to_owned()).filter(|v| !v.is_empty());
    let show = Show::from_hide(std::env::var("LARP_DISCORD_HIDE").ok().as_deref());
    let sink = match std::env::var_os("LARP_DISCORD_STATUS").filter(|v| !v.is_empty()) {
        Some(file) => Sink::File(PathBuf::from(file)),
        None => Sink::Pipe(client_id(std::env::var("LARP_DISCORD_CLIENT_ID").ok().as_deref())),
    };
    match &sink {
        Sink::Pipe(id) => tracing::info!(app_id = %id, ?show, "discord: rich presence on"),
        Sink::File(file) => tracing::info!(file = %file.display(), ?show, "discord: rich presence on, through a status file"),
    }
    if let Err(e) = std::thread::Builder::new().name("svice-discord".into()).spawn(move || run(sink, image, show)) {
        tracing::warn!("discord: could not start the presence thread: {e}");
    }
}

fn run(sink: Sink, image: Option<String>, show: Show) {
    let start = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs());
    let mut sampler = Sampler::new(show);
    match sink {
        Sink::File(file) => write_statuses(&file, &mut sampler, start, image.as_deref()),
        Sink::Pipe(id) => {
            let mut logged = false;
            loop {
                match connect() {
                    Some(pipe) => {
                        logged = false;
                        match session(pipe, &id, &mut sampler, start, image.as_deref()) {
                            Ok(()) => tracing::info!("discord: connection closed"),
                            Err(e) => tracing::warn!("discord: connection lost: {e}"),
                        }
                    }
                    None if !logged => {
                        tracing::warn!("discord: no Discord pipe found; will keep trying");
                        logged = true;
                    }
                    None => {}
                }
                std::thread::sleep(RETRY);
            }
        }
    }
}

/// Writes each new activity to `file` (through a temporary file, so the
/// reader never sees half of one). Discord's rate limit is the reader's.
fn write_statuses(file: &std::path::Path, sampler: &mut Sampler, start: u64, image: Option<&str>) {
    let temporary = file.with_extension("tmp");
    let mut shown: Option<Status> = None;
    let mut warned = false;
    loop {
        let status = sampler.status();
        if shown.as_ref() != Some(&status) {
            let json = activity_json(&status, start, image);
            match std::fs::write(&temporary, &json).and_then(|()| std::fs::rename(&temporary, file)) {
                Ok(()) => {
                    tracing::debug!(details = %status.details, state = %status.state, "discord: status written");
                    shown = Some(status);
                    warned = false;
                }
                Err(e) if !warned => {
                    tracing::warn!("discord: could not write {}: {e}", file.display());
                    warned = true;
                }
                Err(_) => {}
            }
        }
        std::thread::sleep(SAMPLE);
    }
}

/// Reads the title's state every sample.
struct Sampler {
    show: Show,
    last_frame: u64,
    last_at: Instant,
    /// The last character seen, kept while in menus where no player is loaded.
    last_character: Option<&'static str>,
    unknown_logged: Vec<u32>,
}

impl Sampler {
    fn new(show: Show) -> Self {
        Self { show, last_frame: larp_gpu::frame::current(), last_at: Instant::now(), last_character: None, unknown_logged: Vec::new() }
    }

    fn status(&mut self) -> Status {
        let (now_frame, now_at) = (larp_gpu::frame::current(), Instant::now());
        let seconds = now_at.duration_since(self.last_at).as_secs_f64();
        let fps = if seconds > 0.0 { now_frame.saturating_sub(self.last_frame) as f64 / seconds } else { 0.0 };
        (self.last_frame, self.last_at) = (now_frame, now_at);
        let act = activity();
        if let Some(c) = character() {
            self.last_character = Some(c);
        }
        let rate = (!matches!(act, Activity::Menu | Activity::Paused) && fps >= 1.0)
            .then(|| rate_line(fps, larp_gpu::dlssfg::generated_each()));
        let model = matches!(act, Activity::Driving | Activity::Passenger | Activity::Boating | Activity::Flying)
            .then(larp_hle::vehicle::player_vehicle_model)
            .flatten();
        // A vehicle that is not in the list: say so once, so its name can be added.
        if let Some(m) = model
            && car_name(m).is_none()
            && !self.unknown_logged.contains(&m)
        {
            self.unknown_logged.push(m);
            tracing::info!(model_hash = format_args!("{m:#010x}"), "discord: vehicle not in the car list");
        }
        shown_status(self.show, details_line(act, model), self.last_character, rate)
    }
}

/// Bytes waiting to be read from the pipe, without blocking. A synchronous
/// pipe handle serialises I/O, so a thread blocked in a read would stop every
/// write on it; the whole session therefore runs on one thread that only
/// reads what is already there.
#[cfg(windows)]
fn available(pipe: &std::fs::File) -> io::Result<u32> {
    use std::os::windows::io::AsRawHandle;
    unsafe extern "system" {
        fn PeekNamedPipe(
            pipe: *mut core::ffi::c_void,
            buffer: *mut core::ffi::c_void,
            size: u32,
            read: *mut u32,
            available: *mut u32,
            left: *mut u32,
        ) -> i32;
    }
    let mut n = 0u32;
    // SAFETY: a valid pipe handle and out-pointers that live through the call.
    let ok = unsafe {
        PeekNamedPipe(
            pipe.as_raw_handle().cast(),
            core::ptr::null_mut(),
            0,
            core::ptr::null_mut(),
            &mut n,
            core::ptr::null_mut(),
        )
    };
    if ok == 0 { Err(io::Error::last_os_error()) } else { Ok(n) }
}
#[cfg(not(windows))]
fn available(_pipe: &std::fs::File) -> io::Result<u32> {
    Ok(0)
}

/// Handles what Discord has sent: answers pings, notes errors, ends on close.
fn drain(pipe: &mut std::fs::File, accepted: &mut bool) -> io::Result<()> {
    while available(pipe)? >= 8 {
        let (op, body) = read_frame(pipe)?;
        match op {
            OP_PING => write_frame(pipe, OP_PONG, &body)?,
            OP_CLOSE => return Err(io::Error::other("Discord closed the connection")),
            _ if body.contains(r#""evt":"ERROR""#) => tracing::warn!("discord: {}", clip(&body, 300)),
            _ if !*accepted => {
                *accepted = true;
                tracing::info!("discord: status accepted: {}", clip(&body, 200));
            }
            _ => {}
        }
    }
    Ok(())
}

fn session(mut pipe: std::fs::File, id: &str, sampler: &mut Sampler, start: u64, image: Option<&str>) -> io::Result<()> {
    write_frame(&mut pipe, OP_HANDSHAKE, &format!(r#"{{"v":1,"client_id":"{}"}}"#, escape(id)))?;
    let (op, body) = read_frame(&mut pipe)?;
    if op == OP_CLOSE {
        return Err(io::Error::other(format!("handshake refused: {body}")));
    }
    tracing::info!("discord: connected");
    let pid = std::process::id();
    let mut accepted = false;
    let (mut shown, mut sent_at, mut nonce): (Option<Status>, Option<Instant>, u64) = (None, None, 0);
    loop {
        let status = sampler.status();
        let due = sent_at.is_none_or(|t| t.elapsed() >= MIN_UPDATE);
        if due && shown.as_ref() != Some(&status) {
            nonce += 1;
            write_frame(&mut pipe, OP_FRAME, &set_activity(pid, &activity_json(&status, start, image), nonce))?;
            tracing::info!(details = %status.details, state = %status.state, "discord: status sent");
            shown = Some(status);
            sent_at = Some(Instant::now());
        }
        // Wait one sample, looking at the pipe often so pings are answered.
        let until = Instant::now() + SAMPLE;
        while Instant::now() < until {
            drain(&mut pipe, &mut accepted)?;
            std::thread::sleep(Duration::from_millis(250));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_cars_are_named_by_their_game_name() {
        assert_eq!(joaat("sultan"), 0x39da_2754);
        assert_eq!(joaat("elegy"), 0x0bba_2261);
        assert_eq!(details_line(Activity::Driving, Some(0x39da_2754)), "Driving an Emperor Sultan");
        assert_eq!(details_line(Activity::Driving, Some(joaat("TAILGATER"))), "Driving an Obey Tailgater");
        assert_eq!(details_line(Activity::Flying, Some(joaat("buzzard"))), "Flying a Buzzard");
        assert_eq!(details_line(Activity::Boating, Some(joaat("tropic"))), "Out on the water in a Tropic");
        assert_eq!(details_line(Activity::Passenger, Some(0x0bba_2261)), "Riding in an Annis Elegy");
        assert_eq!(details_line(Activity::Driving, Some(1)), "Driving an unknown vehicle");
        // No car, or not in a car: the plain activity line.
        assert_eq!(details_line(Activity::Driving, None), "Cruising Leonida");
        assert_eq!(details_line(Activity::OnFoot, Some(0x39da_2754)), "Exploring Leonida on foot");
    }

    #[test]
    fn the_rate_line_shows_the_generated_rate() {
        assert_eq!(rate_line(30.2, 1), "30 (60) FPS");
        assert_eq!(rate_line(29.4, 0), "30 FPS");
        assert_eq!(rate_line(25.0, 2), "25 (75) FPS");
    }

    #[test]
    fn the_state_line_names_the_character() {
        assert_eq!(state_line(Some("Jason"), Some("30 FPS".into())), "Jason · 30 FPS");
        assert_eq!(state_line(Some("Lucia"), None), "Playing as Lucia");
        assert_eq!(state_line(None, Some("25 FPS".into())), "25 FPS");
        assert_eq!(state_line(None, None), "smirnoff-vICE");
    }

    #[test]
    fn hidden_parts_leave_the_status() {
        let all = Show::from_hide(None);
        assert_eq!(all, Show { activity: true, character: true, fps: true });
        let rate = || Some("30 FPS".to_owned());
        let s = shown_status(all, "Driving a Primo".into(), Some("Jason"), rate());
        assert_eq!((s.details.as_str(), s.state.as_str()), ("Driving a Primo", "Jason · 30 FPS"));
        let no_fps = Show::from_hide(Some(" FPS "));
        let s = shown_status(no_fps, "Driving a Primo".into(), Some("Jason"), rate());
        assert_eq!((s.details.as_str(), s.state.as_str()), ("Driving a Primo", "Playing as Jason"));
        let only_fps = Show::from_hide(Some("activity,character"));
        let s = shown_status(only_fps, "Driving a Primo".into(), Some("Jason"), rate());
        assert_eq!((s.details.as_str(), s.state.as_str()), ("", "30 FPS"));
        let none = Show::from_hide(Some("activity, character, fps"));
        let s = shown_status(none, "Driving a Primo".into(), Some("Jason"), rate());
        assert_eq!((s.details.as_str(), s.state.as_str()), ("", ""));
        let a = activity_json(&s, 5, None);
        assert!(!a.contains("details") && !a.contains("state") && a.contains("buttons"));
    }

    #[test]
    fn escape_handles_quotes_and_controls() {
        assert_eq!(escape("a\"b\\c\n"), "a\\\"b\\\\c\\n");
    }

    #[test]
    fn the_activity_has_a_timer_and_the_download_button() {
        let s = Status { details: "Driving".into(), state: "Jason · 30 FPS".into() };
        let a = activity_json(&s, 100, None);
        assert!(a.contains(r#""details":"Driving""#) && a.contains(r#""start":100"#));
        assert!(a.contains(r#""buttons":[{"label":"Download","url":"https://github.com/ayozetr/smirnoff-vICE"}]"#));
        assert!(!a.contains("assets"));
        assert!(a.starts_with('{') && a.ends_with('}'));
        let with_image = activity_json(&s, 100, Some("cover"));
        assert!(with_image.contains(r#""large_image":"cover""#));
        let j = set_activity(7, &a, 3);
        assert!(j.contains(r#""cmd":"SET_ACTIVITY""#) && j.contains(r#""pid":7"#));
        assert!(j.contains(r#""nonce":"svice-3""#) && j.ends_with(r#""nonce":"svice-3"}"#));
    }

    #[test]
    fn presence_is_on_unless_turned_off_with_the_project_id_by_default() {
        assert!(enabled(None) && enabled(Some("")) && enabled(Some("1")) && enabled(Some(" on ")));
        assert!(!enabled(Some("0")) && !enabled(Some(" OFF ")) && !enabled(Some("false")) && !enabled(Some("no")));
        assert_eq!(client_id(None), CLIENT_ID);
        assert_eq!(client_id(Some("abc")), CLIENT_ID);
        assert_eq!(client_id(Some(" 42 ")), "42");
    }

    #[test]
    fn a_frame_round_trips() {
        let f = encode_frame(1, r#"{"a":1}"#);
        let (op, body) = read_frame(&mut &f[..]).unwrap();
        assert_eq!((op, body.as_str()), (1, r#"{"a":1}"#));
    }

    #[test]
    fn an_oversized_frame_is_refused() {
        let mut f = Vec::new();
        f.extend_from_slice(&1u32.to_le_bytes());
        f.extend_from_slice(&(MAX_FRAME + 1).to_le_bytes());
        assert!(read_frame(&mut &f[..]).is_err());
    }
}

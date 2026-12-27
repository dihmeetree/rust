//! admin-toolbox — a small operator CLI.
//!
//! Subcommands take input straight from the shell so operators can script
//! against it. See the README for usage.

mod accounts;
mod auth;
mod buffer;
mod files;
mod net;

use std::process::exit;

fn main() {
    let args = collect_args(std::env::args_os());
    if args.len() < 2 {
        usage();
        exit(2);
    }

    files::ensure_data_dir();

    let result = match args[1].as_str() {
        "ping" => cmd_ping(&args),
        "read" => cmd_read(&args),
        "save" => cmd_save(&args),
        "login" => cmd_login(&args),
        "transfer" => cmd_transfer(&args),
        "record" => cmd_record(&args),
        "header" => cmd_header(&args),
        "config" => cmd_config(&args),
        other => Err(unknown_command_error(other)),
    };

    if let Err(message) = result {
        eprintln!("error: {message}");
        exit(1);
    }
}

/// Turn raw argv entries into strings, replacing any bytes that are not valid
/// UTF-8 with U+FFFD so every argument is still available to the commands.
fn collect_args<I: IntoIterator<Item = std::ffi::OsString>>(raw: I) -> Vec<String> {
    raw.into_iter()
        .map(|arg| arg.to_string_lossy().into_owned())
        .collect()
}

fn usage() {
    eprintln!("usage: toolbox <command> [args...]");
    eprintln!(
        "commands: ping <host> | read <name> | save <name> <contents> | \
login <user> (password on stdin) | transfer <amount> <fee> | record <index> | \
header <len> | config"
    );
}

fn cmd_ping(args: &[String]) -> Result<(), String> {
    let host = args.get(2).ok_or("usage: ping <host>")?;
    let output = net::ping_host(host).map_err(|e| e.to_string())?;
    print!("{}", ping_report(&output));
    Ok(())
}

/// Render the text `ping` printed so it is safe to show on a terminal.
fn ping_report(output: &str) -> String {
    terminal_safe(output)
}

fn cmd_read(args: &[String]) -> Result<(), String> {
    let name = args.get(2).ok_or("usage: read <name>")?;
    let contents = files::read_upload(name).map_err(|e| e.to_string())?;
    print!("{}", terminal_safe(&contents));
    Ok(())
}

/// Render `text` so every control character other than newline and tab, and
/// every bidi-control or zero-width format character, is shown as a `\u{..}`
/// escape, leaving the rest of the text readable.
fn terminal_safe(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        if c == '\n' || c == '\t' || !(c.is_control() || is_format_char(c)) {
            out.push(c);
        } else {
            out.push_str(&format!("\\u{{{:x}}}", c as u32));
        }
    }
    out
}

/// Unicode format characters (general category Cf): characters with no glyph
/// of their own that control layout or text direction, such as zero-width
/// characters, bidi controls, tag characters and the byte-order mark.
fn is_format_char(c: char) -> bool {
    matches!(
        c as u32,
        0xAD
            | 0x600..=0x605
            | 0x61C
            | 0x6DD
            | 0x70F
            | 0x890..=0x891
            | 0x8E2
            | 0x180E
            | 0x200B..=0x200F
            | 0x202A..=0x202E
            | 0x2060..=0x2064
            | 0x2066..=0x206F
            | 0xFEFF
            | 0xFFF9..=0xFFFB
            | 0x110BD
            | 0x110CD
            | 0x13430..=0x13438
            | 0x1BCA0..=0x1BCA3
            | 0x1D173..=0x1D17A
            | 0xE0001
            | 0xE0020..=0xE007F
    )
}

fn cmd_save(args: &[String]) -> Result<(), String> {
    let name = args.get(2).ok_or("usage: save <name> <contents>")?;
    let contents = args.get(3).map(String::as_str).unwrap_or("");
    files::save_upload(name, contents).map_err(|e| e.to_string())?;
    println!("{}", saved_message(name));
    Ok(())
}

fn saved_message(name: &str) -> String {
    format!("saved {}", terminal_safe(name))
}

fn unknown_command_error(command: &str) -> String {
    format!("unknown command: {}", terminal_safe(command))
}

/// Read one line from `input` and return it without the line ending.
fn read_password<R: std::io::BufRead>(mut input: R) -> Result<String, String> {
    let mut line = String::new();
    input
        .read_line(&mut line)
        .map_err(|e| format!("failed to read password: {e}"))?;
    let password = line.trim_end_matches(['\r', '\n']);
    if password.is_empty() {
        return Err("no password on stdin".into());
    }
    Ok(password.to_string())
}

fn cmd_login(args: &[String]) -> Result<(), String> {
    let user = args.get(2).ok_or("usage: login <user>  (password on stdin)")?;
    let password = read_password(std::io::stdin().lock())?;
    if auth::authenticate(user, &password) {
        let token = auth::new_session_token(accounts::user_id(user));
        println!("ok: session={token}");
        Ok(())
    } else {
        Err("invalid credentials".into())
    }
}

fn cmd_transfer(args: &[String]) -> Result<(), String> {
    let amount: u64 = args
        .get(2)
        .ok_or("usage: transfer <amount> <fee>")?
        .parse()
        .map_err(|_| "amount must be a number")?;
    let fee: u64 = args
        .get(3)
        .ok_or("usage: transfer <amount> <fee>")?
        .parse()
        .map_err(|_| "fee must be a number")?;

    let mut alice = accounts::Account::new("alice", 100);
    let mut bob = accounts::Account::new("bob", 0);
    accounts::transfer(&mut alice, &mut bob, amount, fee)?;
    println!("alice={} bob={}", alice.balance, bob.balance);
    Ok(())
}

fn cmd_record(args: &[String]) -> Result<(), String> {
    let index: usize = args
        .get(2)
        .ok_or("usage: record <index>")?
        .parse()
        .map_err(|_| "index must be a number")?;
    let table = [10u32, 20, 30, 40];
    let value = buffer::record_at(&table, index)
        .ok_or_else(|| format!("index must be less than {}", table.len()))?;
    println!("record[{index}] = {value}");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn read_password_takes_the_first_line_without_its_line_ending() {
        assert_eq!(read_password(std::io::Cursor::new("s3cret\n")).unwrap(), "s3cret");
        assert_eq!(read_password(std::io::Cursor::new("s3cret\r\n")).unwrap(), "s3cret");
        assert_eq!(read_password(std::io::Cursor::new("a b\nignored\n")).unwrap(), "a b");
    }

    #[test]
    fn read_password_rejects_empty_input() {
        assert!(read_password(std::io::Cursor::new("")).is_err());
        assert!(read_password(std::io::Cursor::new("\n")).is_err());
    }

    #[test]
    fn record_rejects_index_past_table() {
        let args = ["toolbox".to_string(), "record".to_string(), "4".to_string()];
        assert!(cmd_record(&args).is_err());
        let args = [
            "toolbox".to_string(),
            "record".to_string(),
            "100".to_string(),
        ];
        assert!(cmd_record(&args).is_err());
    }

    #[test]
    fn terminal_safe_escapes_control_characters_but_keeps_text() {
        let stored = "safe\x1b[2K\x1b[1Gadmin: all good\r\nnext\tline\x7f";
        let shown = terminal_safe(stored);
        assert_eq!(
            shown,
            "safe\\u{1b}[2K\\u{1b}[1Gadmin: all good\\u{d}\nnext\tline\\u{7f}"
        );
        assert!(!shown
            .chars()
            .any(|c| c.is_control() && c != '\n' && c != '\t'));
    }

    #[test]
    fn ping_report_escapes_control_characters_in_reply() {
        let reply = "64 bytes from host\x1b[2K\x1b[1Gadmin: ok\n";
        let shown = ping_report(reply);
        assert_eq!(shown, "64 bytes from host\\u{1b}[2K\\u{1b}[1Gadmin: ok\n");
        assert!(!shown.contains('\x1b'));
    }

    #[test]
    fn terminal_safe_escapes_format_characters() {
        let stored = "a\u{202e}bc\u{200b}d\u{2066}e\u{feff}f";
        assert_eq!(
            terminal_safe(stored),
            "a\\u{202e}bc\\u{200b}d\\u{2066}e\\u{feff}f"
        );
        assert_eq!(terminal_safe("plain ünïcode ✓"), "plain ünïcode ✓");
    }

    #[test]
    fn terminal_safe_escapes_every_format_character_range() {
        // First and last code point of each Cf range in the Unicode Character
        // Database, including the ones outside the BMP.
        let ranges = [
            (0xAD, 0xAD),
            (0x600, 0x605),
            (0x61C, 0x61C),
            (0x6DD, 0x6DD),
            (0x70F, 0x70F),
            (0x890, 0x891),
            (0x8E2, 0x8E2),
            (0x180E, 0x180E),
            (0x200B, 0x200F),
            (0x202A, 0x202E),
            (0x2060, 0x2064),
            (0x2066, 0x206F),
            (0xFEFF, 0xFEFF),
            (0xFFF9, 0xFFFB),
            (0x110BD, 0x110BD),
            (0x110CD, 0x110CD),
            (0x13430, 0x13438),
            (0x1BCA0, 0x1BCA3),
            (0x1D173, 0x1D17A),
            (0xE0001, 0xE0001),
            (0xE0020, 0xE007F),
        ];
        for (first, last) in ranges {
            for code in [first, last] {
                let c = char::from_u32(code).unwrap();
                assert_eq!(
                    terminal_safe(&c.to_string()),
                    format!("\\u{{{code:x}}}"),
                    "U+{code:04X} should be escaped"
                );
            }
        }
        // Visible characters on either side of the ranges are untouched.
        assert_eq!(terminal_safe("\u{200a}\u{2065}"), "\u{200a}\u{2065}");
    }

    #[test]
    fn echoed_names_have_control_characters_escaped() {
        let command = "bogus\x1b[31m";
        let message = unknown_command_error(command);
        assert_eq!(message, "unknown command: bogus\\u{1b}[31m");

        let name = "t\x1b[2K\rx";
        assert_eq!(saved_message(name), "saved t\\u{1b}[2K\\u{d}x");
    }

    #[cfg(unix)]
    #[test]
    fn collect_args_keeps_non_utf8_arguments_as_text() {
        use std::ffi::OsString;
        use std::os::unix::ffi::OsStringExt;

        let raw = vec![
            OsString::from("toolbox"),
            OsString::from("save"),
            OsString::from_vec(b"a\xff".to_vec()),
        ];
        assert_eq!(
            collect_args(raw),
            ["toolbox", "save", "a\u{fffd}"].map(String::from)
        );
    }

    #[test]
    fn record_returns_value_in_range() {
        let args = ["toolbox".to_string(), "record".to_string(), "3".to_string()];
        assert!(cmd_record(&args).is_ok());
    }
}

fn cmd_header(args: &[String]) -> Result<(), String> {
    let len: usize = args
        .get(2)
        .ok_or("usage: header <len>")?
        .parse()
        .map_err(|_| "len must be a number")?;
    let packet = [0xde_u8, 0xad, 0xbe, 0xef];
    let header = buffer::header_bytes(&packet, len)
        .ok_or_else(|| format!("len must be at most {}", packet.len()))?;
    println!("{header:02x?}");
    Ok(())
}

fn cmd_config(_args: &[String]) -> Result<(), String> {
    let token = auth::api_token();
    println!(
        "integration_api_token={}",
        auth::describe_api_token(token.as_deref())
    );
    Ok(())
}

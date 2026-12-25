use std::{env, fs, io::Write};
use weave_rs::{combine, parse};
const HELP:&str="weave-rs compare LEFT.html RIGHT.html\nweave-rs rescue CURRENT.html BACKUP.html [MORE.html ...] [--out NEW.html]\nweave-rs merge FIRST.html SECOND.html [MORE.html ...] [--out NEW.html]\nMerge and rescue print only counts without --out. Existing files are never overwritten.";
fn run() -> Result<(), String> {
    let mut args: Vec<_> = env::args().skip(1).collect();
    if args.is_empty() || args[0] == "--help" {
        println!("{HELP}");
        return Ok(());
    }
    let output = if args.len() > 2 && args[args.len() - 2] == "--out" {
        let path = args.pop().unwrap();
        args.pop();
        if !path.to_lowercase().ends_with(".html") {
            return Err("Output must end in .html".into());
        }
        Some(path)
    } else {
        None
    };
    if args.len() < 3
        || !matches!(args[0].as_str(), "rescue" | "merge" | "compare")
        || args.iter().any(|a| a.starts_with("--"))
    {
        return Err(HELP.into());
    }
    let mut current = None;
    let mut input = vec![];
    let mut skipped = 0;
    for (i, file) in args[1..].iter().enumerate() {
        let raw = fs::read_to_string(file).map_err(|e| format!("{file}: {e}"))?;
        let (links, n) = parse(&raw).map_err(|e| format!("{file}: {e}"))?;
        skipped += n;
        if links.is_empty() {
            return Err(format!(
                "{file}: no usable HTTP(S) bookmarks. Check export before continuing."
            ));
        }
        if i == 0 && args[0] != "merge" {
            current = Some(links)
        } else {
            input.extend(links)
        }
    }
    if args[0] == "compare" {
        if args.len() != 3 || output.is_some() {
            return Err(HELP.into());
        }
        let left: std::collections::BTreeSet<_> =
            current.unwrap().into_iter().map(|l| l.href).collect();
        let right: std::collections::BTreeSet<_> = input.into_iter().map(|l| l.href).collect();
        for url in left.difference(&right) {
            println!("Left only\t{url}")
        }
        for url in right.difference(&left) {
            println!("Right only\t{url}")
        }
        println!(
            "Shared: {} | unsupported: {skipped}",
            left.intersection(&right).count()
        );
        return Ok(());
    }
    let total = input.len();
    let (html, count, existing) = combine(current, input);
    println!("Selected: {count} | already in current: {existing} | repeated in folder: {} | unsupported across inputs: {skipped}",total-count-existing);
    if let Some(path) = output {
        if count == 0 {
            println!("No output needed.");
            return Ok(());
        }
        let mut file = fs::File::create_new(&path).map_err(|e| format!("{path}: {e}"))?;
        file.write_all(html.as_bytes())
            .and_then(|_| file.sync_all())
            .map_err(|e| format!("Incomplete output: {e}"))?;
        println!("Saved {path}");
    }
    Ok(())
}
fn main() {
    if let Err(e) = run() {
        eprintln!("{e}");
        std::process::exit(1)
    }
}

// What the build script does to every message, and the tests check: included by both.

/// The messages about things of the SolidCraft project that this program only points at: they say
/// whose they are.
const OF_THE_PROJECT: &[&str] = &["links.", "help.project_manual"];

/// The program's own file types, by the ones SolidCraft has (the longer names first).
const FILE_TYPES: &[(&str, &str)] =
    &[(".scdwgt", ".wcaddwgt"), (".scdwg", ".wcaddwg"), (".scprt", ".wcadprt"), (".scasm", ".wcadasm"), (".sc", ".wcad")];

/// The program and its file types have their own names (`solidcraft_look::brand::NAME`,
/// `solidcraft_io::DESIGN_EXT`) in every language, with the catalogs as the project translates them.
fn own_text(id: &str, text: &str) -> String {
    if OF_THE_PROJECT.iter().any(|start| id.starts_with(start)) {
        return text.to_string();
    }
    let mut own = text.replace("SolidCraft", "Witness CAD");
    for (theirs, ours) in FILE_TYPES {
        own = replace_word(&own, theirs, ours);
    }
    // The Workshop is the SolidCraft project's: the window that opens something from it says so.
    if id.starts_with("workshop.title_") {
        own = own.replace("Workshop", "SolidCraft Workshop");
    }
    own
}

/// `from` as `to` where no letter or digit follows it (`.sc`, not `.scan`).
fn replace_word(text: &str, from: &str, to: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some((before, after)) = rest.split_once(from) {
        out.push_str(before);
        out.push_str(if after.starts_with(|c: char| c.is_ascii_alphanumeric()) { from } else { to });
        rest = after;
    }
    out.push_str(rest);
    out
}

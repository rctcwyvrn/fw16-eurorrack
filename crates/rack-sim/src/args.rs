pub const USAGE: &str = "\
usage: rack-sim PATCH.json [--midi NAME]   play a patch
       rack-sim --list-midi                show the MIDI inputs

--midi NAME takes the first input whose name contains NAME. Without it, the
first real input is used.";

/// The command line.
#[derive(Debug, Default, PartialEq)]
pub struct Args {
    /// `None` lists the MIDI inputs.
    pub patch: Option<String>,
    pub midi: Option<String>,
}

impl Args {
    pub fn parse(words: impl Iterator<Item = String>) -> Result<Self, String> {
        let mut words = words;
        let mut args = Self::default();
        let mut list = false;
        while let Some(word) = words.next() {
            match word.as_str() {
                "--list-midi" => list = true,
                "--midi" => args.midi = Some(words.next().ok_or("--midi needs a name")?),
                _ if word.starts_with('-') => return Err(format!("unknown option {word}")),
                _ if args.patch.is_some() => return Err("only one patch can play".into()),
                _ => args.patch = Some(word),
            }
        }
        match (list, &args.patch) {
            (false, None) => Err("which patch?".into()),
            (true, Some(_)) => Err("--list-midi does not take a patch".into()),
            _ => Ok(args),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(line: &str) -> Result<Args, String> {
        Args::parse(line.split_whitespace().map(String::from))
    }

    #[test]
    fn reads_the_command_line() {
        let args = parse("--midi Key a.json").unwrap();
        assert_eq!(args, Args { patch: Some("a.json".into()), midi: Some("Key".into()) });
        assert_eq!(parse("--list-midi").unwrap(), Args::default());
        for wrong in ["", "a b", "--midi", "--loud a", "--list-midi a"] {
            assert!(parse(wrong).is_err(), "{wrong}");
        }
    }
}

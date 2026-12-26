use crate::project::Project;
use anyhow::{Context, Result, ensure};
use serde_json::json;

const KEY: &str = "signals";

fn head(scene: &str) -> String {
    format!("scenes/{scene}.toml")
}

impl Project {
    pub fn scene_signals(&self, scene: &str) -> Vec<String> {
        let all = self.root(&head(scene)).and_then(|root| self.get(root, KEY));
        let all = all.as_ref().and_then(|v| v.as_array()).into_iter().flatten();
        all.filter_map(|v| v.as_str().map(String::from)).collect()
    }
    pub fn script_signals(&self, scene: &str) -> Vec<String> {
        let texts = self.every_text();
        let others = |file: &str| {
            let name = file.strip_prefix("scripts/").and_then(|f| f.strip_suffix(".luau"));
            name.is_some_and(|n| n != scene && texts.contains(&head(n)))
        };
        let own = |f: &&String| f.ends_with(".luau") && !f.starts_with("packages/") && !others(f);
        let mut all: Vec<String> =
            texts.iter().filter(own).filter_map(|f| self.now(f)).flat_map(|t| said(&t)).collect();
        all.sort();
        all.dedup();
        all
    }
    pub fn add_signal(&mut self, scene: &str, name: &str) -> Result<()> {
        ensure!(is_name(name), "a signal needs a name without spaces, commas and quotes, for example paid");
        let mut all = self.scene_signals(scene);
        if all.iter().any(|n| n == name) {
            return Ok(());
        }
        all.push(name.into());
        self.put_signals(scene, &all)
    }
    pub fn drop_signal(&mut self, scene: &str, name: &str) -> Result<()> {
        let mut all = self.scene_signals(scene);
        all.retain(|n| n != name);
        self.put_signals(scene, &all)
    }
    fn put_signals(&mut self, scene: &str, all: &[String]) -> Result<()> {
        let file = head(scene);
        let root = self.root(&file).with_context(|| format!("{file} is not open"))?;
        if all.is_empty() { self.unset(root, KEY) } else { self.set(root, KEY, json!(all)) }
    }
}
fn is_name(name: &str) -> bool {
    !name.is_empty() && !name.contains(|c: char| c.is_whitespace() || ",\"'[]\\".contains(c))
}
fn said(text: &str) -> Vec<String> {
    let code = text.lines().map(|l| l.split("--").next().unwrap_or_default());
    code.flat_map(|line| {
        line.match_indices("signal(").filter_map(move |(at, word)| {
            let before = line[..at].chars().next_back();
            let rest = line[at + word.len()..].trim_start();
            let quote = rest.chars().next().filter(|c| "\"'".contains(*c))?;
            let (name, _) = rest[1..].split_once(quote)?;
            let is_own = before.is_none_or(|c| !c.is_alphanumeric() && c != '_');
            (is_own && is_name(name)).then(|| name.to_string())
        })
    })
    .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_script_tells_which_signals_it_gives() {
        let text = "signal(\"paid\", true)\nif x then parts.signal('rain') end -- signal(\"old\")\n\
                    my_signal(\"no\") signal(name) signal(\"two words\")\n";
        assert_eq!(said(text), ["paid", "rain"]);
    }
    #[test]
    fn a_signal_of_the_scene_comes_and_goes() {
        let dir = std::env::temp_dir().join(format!("skald_signals_{}", std::process::id()));
        let scene = dir.join("scenes/start.toml");
        std::fs::create_dir_all(scene.parent().unwrap()).unwrap();
        std::fs::write(&scene, "[[object]]\nname = \"door\"\n").unwrap();
        let mut p = Project::new(&dir);
        p.open_scene("start").unwrap();
        p.add_signal("start", "paid").unwrap();
        p.add_signal("start", "paid").unwrap();
        p.add_signal("start", "rain").unwrap();
        assert_eq!(p.scene_signals("start"), ["paid", "rain"]);
        assert!(p.text("scenes/start.toml").unwrap().starts_with("signals = [\"paid\", \"rain\"]\n"));
        assert!(p.add_signal("start", "two words").is_err());
        p.drop_signal("start", "rain").unwrap();
        p.drop_signal("start", "paid").unwrap();
        assert_eq!(p.scene_signals("start"), Vec::<String>::new());
        assert!(!p.text("scenes/start.toml").unwrap().contains("signals"));
        std::fs::remove_dir_all(dir).unwrap();
    }
}

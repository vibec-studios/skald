use super::{plays, plays_alone};
use crate::paper::{Host, real_shaders};
use anyhow::{Result, ensure};

const LAB: &str = "tests/lab/shaders";

#[test]
fn shaders_of_a_game_reach_only_for_pictures_that_are_there() -> Result<()> {
    let Some(shaders) = real_shaders() else { return Ok(()) };
    let mut wrong = vec![];
    for host in [Host::Plays("uhd"), Host::Strong] {
        let mut given = 0;
        for folder in [LAB, "crates/skald-start/shaders"] {
            match plays(host, folder, shaders.clone()) {
                Ok(n) => given += n,
                Err(e) => wrong.push(format!("{e:#}")),
            }
        }
        if given == 0 {
            wrong.push(format!("{host:?}: no shader ever took a picture that a game chose"));
        }
    }
    wrong.extend(plays_alone(LAB, "frost", shaders).err().map(|e| format!("a shader alone: {e:#}")));
    ensure!(wrong.is_empty(), "{}", wrong.join("\n"));
    Ok(())
}

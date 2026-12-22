use std::process::Command;

use super::RemapError;

const HIDUTIL: &str = "/usr/bin/hidutil";

/// A keyboard that is not connected is no error: `hidutil` matches nothing and succeeds.
pub(super) fn run(commands: &[Vec<String>]) -> Result<(), RemapError> {
    for args in commands {
        let out = Command::new(HIDUTIL)
            .args(args)
            .output()
            .map_err(|err| RemapError::Hidutil(err.to_string()))?;
        if !out.status.success() {
            let stderr = String::from_utf8_lossy(&out.stderr);
            return Err(RemapError::Hidutil(stderr.trim().to_owned()));
        }
    }
    Ok(())
}

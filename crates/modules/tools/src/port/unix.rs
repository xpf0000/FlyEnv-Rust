use super::*;
use flyenv_platform::command::command_output_with_limit;
use std::{process::Command, time::Duration};

#[cfg(target_os = "linux")]
pub(super) fn owners(port: u16) -> Result<Vec<u32>> {
    use flyenv_platform::helper::{Endpoint, maintenance::VERSION};
    let endpoint = Endpoint::system();
    let peer = endpoint.business_peer(&[VERSION])?;
    let (_, data) = endpoint.call("tools", "getPortPids", &[port.to_string()], Some(peer))?;
    data.as_array()
        .ok_or_else(invalid)?
        .iter()
        .map(|row| {
            row["PID"]
                .as_str()
                .filter(|pid| digits(pid))
                .and_then(|pid| pid.parse().ok())
                .ok_or_else(invalid)
        })
        .collect()
}

#[cfg(not(target_os = "linux"))]
pub(super) fn owners(port: u16) -> Result<Vec<u32>> {
    let result = flyenv_platform::command::command_output(
        Command::new("/usr/sbin/lsof")
            .arg("-nP")
            .arg(format!("-i:{port}")),
        Duration::from_secs(15),
    )?;
    if !result.status.success() {
        if result.status.code() == Some(1) && result.stdout.is_empty() && result.stderr.is_empty() {
            return Ok(vec![]);
        }
        return Err(Error::new(
            "portQuery",
            format!(
                "lsof {}: {}",
                result.status,
                String::from_utf8_lossy(&result.stderr)
            ),
        ));
    }
    let mut roots = vec![];
    for line in String::from_utf8_lossy(&result.stdout)
        .lines()
        .filter(|line| !line.trim().is_empty())
    {
        let mut fields = line.split_whitespace();
        let name = fields.next().ok_or_else(invalid)?;
        let pid = fields.next().ok_or_else(invalid)?;
        if name.eq_ignore_ascii_case("command") && pid.eq_ignore_ascii_case("pid") {
            continue;
        }
        fields.next().ok_or_else(invalid)?;
        if !pid.bytes().all(|b| b.is_ascii_digit()) {
            return Err(Error::new("portQuery", "Invalid lsof process list output"));
        }
        roots.push(pid.parse().map_err(|_| invalid())?);
    }
    if roots.is_empty() {
        return Err(Error::new("portQuery", "lsof returned no process rows"));
    }
    Ok(roots)
}

fn digits(value: &str) -> bool {
    !value.is_empty() && value.bytes().all(|b| b.is_ascii_digit())
}

fn created(fields: &[&str]) -> Result<String> {
    let months = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    let month = months
        .iter()
        .position(|m| *m == fields[1])
        .ok_or_else(invalid)?
        + 1;
    let day: u8 = fields[2].parse().map_err(|_| invalid())?;
    let time = fields[3];
    let year = fields[4];
    if !matches!(
        fields[0].as_bytes(),
        [b'A'..=b'Z', b'a'..=b'z', b'a'..=b'z']
    ) || fields[2].len() > 2
        || !digits(fields[2])
        || !(1..=31).contains(&day)
        || year.len() != 4
        || !digits(year)
        || time.len() != 8
        || time.split(':').count() != 3
        || time.split(':').enumerate().any(|(i, n)| {
            n.len() != 2
                || !digits(n)
                || !n
                    .parse::<u8>()
                    .is_ok_and(|value| value < if i == 0 { 24 } else { 60 })
        })
    {
        return Err(invalid());
    }
    Ok(format!("{year}-{month:02}-{day:02}T{time}Z"))
}

fn parse(input: &str) -> Result<Vec<Row>> {
    if input.trim().is_empty() {
        return Err(Error::new("portQuery", "ps returned an empty process list"));
    }
    input
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| {
            let fields: Vec<_> = line.split_whitespace().collect();
            if fields.len() < 8 || !digits(fields[1]) || !digits(fields[2]) {
                return Err(invalid());
            }
            Ok(Row {
                pid: fields[1].parse().map_err(|_| invalid())?,
                ppid: fields[2].parse().map_err(|_| invalid())?,
                user: fields[0].to_owned(),
                created: created(&fields[3..8])?,
                command: fields[8..].join(" "),
            })
        })
        .collect()
}

pub(super) fn list() -> Result<Vec<Row>> {
    let result = command_output_with_limit(
        Command::new("/bin/ps")
            .args(["axww", "-o", "user=,pid=,ppid=,lstart=,command="])
            .env("LC_ALL", "C")
            .env("LANG", "C")
            .env("TZ", "UTC"),
        Duration::from_secs(15),
        16 * 1024 * 1024,
    )?;
    if !result.status.success() {
        return Err(Error::new(
            "portQuery",
            format!(
                "ps {}: {}",
                result.status,
                String::from_utf8_lossy(&result.stderr)
            ),
        ));
    }
    parse(&String::from_utf8_lossy(&result.stdout))
}

pub(super) fn stop(pids: &[u32]) -> Result<()> {
    use rustix::process::{Pid, Signal, kill_process};
    let mut failures = vec![];
    for &pid in pids {
        if !(2..=i32::MAX as u32).contains(&pid) {
            failures.push(format!("Invalid PID: {pid}"));
            continue;
        }
        let pid = Pid::from_raw(pid as i32).ok_or_else(invalid)?;
        if let Err(e) = kill_process(pid, Signal::KILL)
            && e != rustix::io::Errno::SRCH
        {
            failures.push(format!("{}: {e}", pid.as_raw_nonzero()));
        }
    }
    if !failures.is_empty() {
        return Err(Error::new("portStop", failures.join("\n")));
    }
    Ok(())
}

#[test]
fn ps_times_are_comparable_and_malformed_results_do_not_mean_no_match() {
    let rows =
        parse("u 20 1 Wed Nov 12 01:11:31 2025 first  cmd\nu 5 20 Wed Jan  1 09:10:30 2025 other")
            .unwrap();
    assert!(rows[0].created > rows[1].created);
    assert_eq!(rows[0].command, "first cmd");
    for bad in [
        "",
        "x 301",
        "foo +20 1 Wed Nov 12 01:11:31 2025 cmd",
        "foo 20 +1 Wed Nov 12 01:11:31 2025 cmd",
        "u 1 2 xxx Nov 12 01:11:31 2025 cmd",
        "u 1 2 Wed Nov +1 01:11:31 2025 cmd",
        "u 1 2 Wed Nov 001 01:11:31 2025 cmd",
        "u 1 2 Wed Nov 12 +1:11:31 2025 cmd",
        "foo 20 abc Wed Nov 12 01:11:31 2025 cmd",
        "u 1 2 Wed BAD 01 01:11:31 2025 cmd",
    ] {
        assert!(parse(bad).is_err());
    }
}

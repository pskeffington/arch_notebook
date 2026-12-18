mod community;
mod edge_connectivity;
mod layout;
mod proximity;

use eframe::egui;
use quick_xml::{
    Reader as XmlReader, escape::resolve_predefined_entity, events::Event as XmlEvent,
};
use rusqlite::{
    Connection, ErrorCode, InterruptHandle, OpenFlags, OptionalExtension, TransactionBehavior,
    params_from_iter,
    types::{Value, ValueRef},
};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, HashMap, HashSet, VecDeque},
    env, fs,
    hash::{BuildHasher, Hash, Hasher},
    io::{BufRead, BufReader, Read, Write},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::{
        Arc, Mutex, OnceLock,
        atomic::{AtomicBool, AtomicUsize, Ordering},
        mpsc::{self, Receiver},
    },
    thread,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};
use uuid::Uuid;

const CURRENT_CASE_FORMAT_VERSION: u32 = 19;
const SQL_QUERY_TIMEOUT_MINUTES: u16 = 15;
const MAX_SQL_QUERY_TIMEOUT_MINUTES: u16 = 1440;
const SQL_PLAN_TIMEOUT_SECONDS: u64 = 30;
const SQL_PLAN_TIMEOUT: Duration = Duration::from_secs(SQL_PLAN_TIMEOUT_SECONDS);
const SQL_ENTITY_LOOKUP_TIMEOUT_SECONDS: u64 = 120;
const SQL_ENTITY_LOOKUP_MAX_ROWS: usize = 20;
const SQL_SEED_REVIEW_PAGE_SIZE: usize = 200;
const SQL_ENTITY_LOOKUP_MAX_COLUMNS: usize = 64;
const SQL_ENTITY_LOOKUP_MAX_CELL_BYTES: usize = 1024;
const SQL_ENTITY_LOOKUP_MAX_TOTAL_BYTES: usize = 64 * 1024;
const SQL_ENTITY_LOOKUP_MAX_SCANNED_ROWS: usize = 1_000_000;
const SQL_SEED_REVIEW_MAX_EXTRA_COLUMNS: usize = 16;
const SQL_SEED_REVIEW_MAX_EXTRA_CELL_BYTES: usize = 256;
const SQL_SEED_REVIEW_MAX_EXTRA_ROW_BYTES: usize = 4096;
const SQLITE_LOCK_RETRY_ATTEMPTS: usize = 3;
const SQLITE_LOCK_RETRY_DELAY: Duration = Duration::from_secs(2);
const MAX_CHART_DIAGNOSTIC_SAMPLES_PER_METRIC: usize = 64;

static CHART_DIAGNOSTIC_PATH: OnceLock<Option<PathBuf>> = OnceLock::new();
static CHART_DIAGNOSTIC_COUNTS: OnceLock<Mutex<HashMap<&'static str, usize>>> = OnceLock::new();
#[cfg(test)]
static DISABLE_CHART_ROUTE_CULLING_FOR_BENCHMARK: AtomicBool = AtomicBool::new(false);
#[cfg(test)]
static APP_UPDATE_PHASE_SAMPLE: Mutex<Option<AppUpdatePhaseSample>> = Mutex::new(None);

#[cfg(test)]
#[derive(Clone, Copy, Debug, Default)]
struct AppUpdatePhaseSample {
    early_worker_poll_ns: u128,
    relationship_type_batch_ns: u128,
    background_worker_poll_ns: u128,
    community_layout_poll_ns: u128,
    community_analysis_poll_ns: u128,
    path_analysis_poll_ns: u128,
    external_case_update_poll_ns: u128,
    state_prepare_ns: u128,
    chart_state_snapshot_ns: u128,
    chart_tab_toolbar_ns: u128,
    chart_left_panel_ns: u128,
    chart_analysis_panel_ns: u128,
    chart_prepare_ns: u128,
    chart_scene_setup_ns: u128,
    chart_dense_overview_ns: u128,
    chart_canvas_pre_scene_ns: u128,
    chart_canvas_render_ns: u128,
    chart_canvas_post_entity_ns: u128,
    chart_canvas_post_navigator_ns: u128,
    chart_canvas_panel_ns: u128,
    chart_most_connected_ns: u128,
    chart_most_connected_rank_request_ns: u128,
    chart_most_connected_relationship_filter_ns: u128,
    chart_navigator_ns: u128,
    chart_relationship_paint_ns: u128,
    chart_entity_paint_ns: u128,
    central_panel_ns: u128,
    topology_poll_ns: u128,
    total_ns: u128,
}

#[cfg(test)]
fn take_app_update_phase_sample() -> Option<AppUpdatePhaseSample> {
    APP_UPDATE_PHASE_SAMPLE
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .take()
}

#[cfg(test)]
fn clear_app_update_phase_sample() {
    *APP_UPDATE_PHASE_SAMPLE
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner) = None;
}

fn record_chart_diagnostic(
    metric: &'static str,
    elapsed: Duration,
    entity_count: usize,
    relationship_count: usize,
    label_count: usize,
) {
    let path = CHART_DIAGNOSTIC_PATH
        .get_or_init(|| env::var_os("ARCH_NOTEBOOK_CHART_DIAGNOSTICS").map(PathBuf::from));
    let Some(path) = path else { return };
    let counts = CHART_DIAGNOSTIC_COUNTS.get_or_init(|| Mutex::new(HashMap::new()));
    let Ok(mut counts) = counts.lock() else {
        return;
    };
    let count = counts.entry(metric).or_default();
    if *count >= MAX_CHART_DIAGNOSTIC_SAMPLES_PER_METRIC {
        return;
    }
    *count += 1;
    let event = serde_json::json!({
        "schema_version": 1,
        "event": "chart_cpu_timing",
        "metric": metric,
        "sample": *count,
        "elapsed_ns": elapsed.as_nanos(),
        "entities": entity_count,
        "relationship_records": relationship_count,
        "labels": label_count,
        "sample_cap_per_metric": MAX_CHART_DIAGNOSTIC_SAMPLES_PER_METRIC,
        "measurement_scope": "native_app_cpu_work_not_frame_presentation",
    });
    if let Ok(mut output) = fs::OpenOptions::new().create(true).append(true).open(path) {
        let _ = writeln!(output, "{event}");
    }
}

fn case_disk_signature(path: &Path) -> Option<(u64, SystemTime)> {
    let metadata = fs::metadata(path).ok()?;
    Some((metadata.len(), metadata.modified().ok()?))
}

fn sqlite_capture_error(error: rusqlite::Error, retryable_lock: &AtomicBool) -> String {
    if matches!(
        &error,
        rusqlite::Error::SqliteFailure(failure, _)
            if matches!(failure.code, ErrorCode::DatabaseBusy | ErrorCode::DatabaseLocked)
    ) {
        retryable_lock.store(true, Ordering::Release);
    }
    error.to_string()
}

fn enforce_sqlite_query_only(connection: &Connection) -> rusqlite::Result<()> {
    connection.pragma_update(None, "query_only", true)
}

fn default_sql_query_timeout_minutes() -> u16 {
    SQL_QUERY_TIMEOUT_MINUTES
}

fn sql_query_timeout_message(timeout_minutes: u16) -> String {
    format!("SQL query exceeded the {timeout_minutes} minute execution limit")
}

fn sql_schema_adaptation_kind(error: &str) -> Option<&'static str> {
    let error = error.to_ascii_lowercase();
    if error.contains("no such table:") {
        Some("missing_table")
    } else if error.contains("no such column:") || error.contains("has no column named") {
        Some("missing_column")
    } else if error.contains("ambiguous column name:") {
        Some("ambiguous_column")
    } else {
        None
    }
}

fn sql_schema_adaptation_hint(error: &str) -> Option<&'static str> {
    match sql_schema_adaptation_kind(error) {
        Some("ambiguous_column") => Some(
            "the column exists in multiple joined tables; qualify it with the intended table or alias, then validate the query before saving",
        ),
        Some(_) => Some(
            "the source schema may have changed; inspect the SQLite schema, rebuild or edit the query, then validate it before saving",
        ),
        None => None,
    }
}

fn sql_schema_adaptation_reference(error: &str) -> Option<String> {
    let lowercase = error.to_ascii_lowercase();
    [
        "no such table:",
        "no such column:",
        "has no column named",
        "ambiguous column name:",
    ]
    .into_iter()
    .find_map(|marker| {
        let start = lowercase.find(marker)? + marker.len();
        let reference = error.get(start..)?;
        let reference_lowercase = reference.to_ascii_lowercase();
        let context_start = [" in select ", " at offset "]
            .into_iter()
            .filter_map(|context| reference_lowercase.find(context))
            .min()
            .unwrap_or(reference.len());
        let reference = reference.get(..context_start)?.trim();
        (!reference.is_empty()).then(|| reference.to_owned())
    })
}

fn sql_schema_adaptation_details(error: &str) -> Option<SqlSchemaAdaptation> {
    Some(SqlSchemaAdaptation {
        kind: sql_schema_adaptation_kind(error)?.to_owned(),
        reference: sql_schema_adaptation_reference(error),
        hint: sql_schema_adaptation_hint(error).map(str::to_owned),
    })
}

fn install_automation_schedule_command(
    case_path: &Path,
    schedule: &str,
    schedule_time: &str,
    schedule_weekday: u8,
    schedule_month_day: u8,
    chart_export_dir: &str,
    require_usable_connections: bool,
    progress: &Arc<Mutex<String>>,
) -> Result<String, String> {
    let executable =
        env::current_exe().map_err(|error| format!("cannot locate app executable: {error}"))?;
    let mut command: Command;
    #[cfg(target_os = "linux")]
    {
        let packaged_installer = executable
            .parent()
            .unwrap_or_else(|| Path::new("."))
            .join("arch-notebook-install-automation");
        if packaged_installer.is_file() {
            command = Command::new(packaged_installer);
            command.arg(case_path).arg(executable);
        } else {
            command = Command::new("bash");
            command
                .arg(
                    Path::new(env!("CARGO_MANIFEST_DIR"))
                        .join("scripts/install-linux-automation.sh"),
                )
                .arg(case_path)
                .arg(executable);
        }
    }
    #[cfg(target_os = "macos")]
    {
        let contents = executable
            .parent()
            .and_then(Path::parent)
            .ok_or_else(|| "app executable is not inside an application bundle".to_string())?;
        let app_bundle = contents
            .parent()
            .ok_or_else(|| "application bundle path could not be resolved".to_string())?;
        let installer = contents.join("Resources/install-macos-automation.sh");
        command = Command::new("bash");
        let installer = if installer.is_file() {
            installer
        } else {
            Path::new(env!("CARGO_MANIFEST_DIR")).join("scripts/install-macos-automation.sh")
        };
        command.arg(installer).arg(case_path).arg(app_bundle);
    }
    #[cfg(not(any(target_os = "linux", target_os = "macos")))]
    {
        let _ = (
            case_path,
            schedule,
            schedule_time,
            schedule_weekday,
            executable,
        );
        return Err("scheduled SQL automation is supported on Linux and macOS".into());
    }
    command.env("ARCH_NOTEBOOK_AUTOMATION_SCHEDULE", schedule);
    command.env("ARCH_NOTEBOOK_AUTOMATION_TIME", schedule_time);
    command.env(
        "ARCH_NOTEBOOK_AUTOMATION_WEEKDAY",
        schedule_weekday.to_string(),
    );
    command.env(
        "ARCH_NOTEBOOK_AUTOMATION_MONTH_DAY",
        schedule_month_day.to_string(),
    );
    command.env("ARCH_NOTEBOOK_CHART_EXPORT_DIR", chart_export_dir);
    command.env(
        "ARCH_NOTEBOOK_REQUIRE_USABLE_CONNECTIONS",
        if require_usable_connections {
            "true"
        } else {
            "false"
        },
    );
    command.stdout(Stdio::piped()).stderr(Stdio::piped());
    let mut child = command
        .spawn()
        .map_err(|error| format!("could not launch schedule installer: {error}"))?;
    let Some(stdout) = child.stdout.take() else {
        let _ = child.kill();
        let _ = child.wait();
        return Err("schedule installer output stream is unavailable".into());
    };
    let Some(stderr) = child.stderr.take() else {
        let _ = child.kill();
        let _ = child.wait();
        return Err("schedule installer diagnostic stream is unavailable".into());
    };
    let stdout_worker = thread::spawn(move || {
        let mut output = String::new();
        BufReader::new(stdout)
            .read_to_string(&mut output)
            .map(|_| output)
            .map_err(|error| error.to_string())
    });
    let progress = Arc::clone(progress);
    let stderr_worker = thread::spawn(move || {
        let mut diagnostics = String::new();
        for line in BufReader::new(stderr).lines() {
            let Ok(line) = line else {
                continue;
            };
            let progress_line = line
                .strip_prefix("ARCH_NOTEBOOK_PREFLIGHT_PROGRESS ")
                .or_else(|| line.strip_prefix("ARCH_NOTEBOOK_SQL_PROGRESS "));
            if let Some(progress_line) = progress_line {
                if let Ok(mut current) = progress.lock() {
                    *current = progress_line.to_owned();
                }
            } else {
                diagnostics.push_str(&line);
                diagnostics.push('\n');
            }
        }
        diagnostics
    });
    let status = match child.wait() {
        Ok(status) => status,
        Err(error) => {
            let _ = child.kill();
            let _ = child.wait();
            let _ = stdout_worker.join();
            let _ = stderr_worker.join();
            return Err(format!("could not wait for schedule installer: {error}"));
        }
    };
    let stdout = stdout_worker
        .join()
        .map_err(|_| "schedule installer output reader stopped unexpectedly".to_owned())?
        .map_err(|error| format!("could not read schedule installer output: {error}"))?
        .trim()
        .to_owned();
    let stderr = stderr_worker
        .join()
        .unwrap_or_else(|_| "schedule installer diagnostic reader stopped unexpectedly".into())
        .trim()
        .to_owned();
    if status.success() {
        Ok(if stdout.is_empty() {
            "SQL AUTOMATION SCHEDULE INSTALLED".into()
        } else {
            stdout
        })
    } else {
        Err(if stderr.is_empty() {
            format!(
                "schedule installer exited with {}{}",
                status,
                if stdout.is_empty() {
                    String::new()
                } else {
                    format!(": {stdout}")
                }
            )
        } else {
            stderr
        })
    }
}

fn remove_automation_schedule_command(case_path: &Path) -> Result<String, String> {
    let executable =
        env::current_exe().map_err(|error| format!("cannot locate app executable: {error}"))?;
    let mut command: Command;
    #[cfg(target_os = "linux")]
    {
        let packaged_installer = executable
            .parent()
            .unwrap_or_else(|| Path::new("."))
            .join("arch-notebook-install-automation");
        if packaged_installer.is_file() {
            command = Command::new(packaged_installer);
            command.arg("--remove").arg(case_path);
        } else {
            command = Command::new("bash");
            command
                .arg(
                    Path::new(env!("CARGO_MANIFEST_DIR"))
                        .join("scripts/install-linux-automation.sh"),
                )
                .arg("--remove")
                .arg(case_path);
        }
    }
    #[cfg(target_os = "macos")]
    {
        let contents = executable
            .parent()
            .and_then(Path::parent)
            .ok_or_else(|| "app executable is not inside an application bundle".to_string())?;
        let packaged_installer = contents.join("Resources/install-macos-automation.sh");
        let installer = if packaged_installer.is_file() {
            packaged_installer
        } else {
            Path::new(env!("CARGO_MANIFEST_DIR")).join("scripts/install-macos-automation.sh")
        };
        command = Command::new("bash");
        command.arg(installer).arg("--remove").arg(case_path);
    }
    #[cfg(not(any(target_os = "linux", target_os = "macos")))]
    {
        let _ = (executable, case_path);
        return Err("scheduled SQL automation is supported on Linux and macOS".into());
    }
    let output = command
        .output()
        .map_err(|error| format!("could not launch schedule remover: {error}"))?;
    let stdout = String::from_utf8_lossy(&output.stdout).trim().to_string();
    let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
    if output.status.success() {
        Ok(if stdout.is_empty() {
            "SQL AUTOMATION SCHEDULE REMOVED".into()
        } else {
            stdout
        })
    } else {
        Err(if stderr.is_empty() {
            format!("schedule remover exited with {}", output.status)
        } else {
            stderr
        })
    }
}

fn check_automation_schedule_command(case_path: &Path) -> Result<String, String> {
    let executable =
        env::current_exe().map_err(|error| format!("cannot locate app executable: {error}"))?;
    let mut command: Command;
    #[cfg(target_os = "linux")]
    {
        let packaged_installer = executable
            .parent()
            .unwrap_or_else(|| Path::new("."))
            .join("arch-notebook-install-automation");
        if packaged_installer.is_file() {
            command = Command::new(packaged_installer);
            command.arg("--status").arg(case_path);
        } else {
            command = Command::new("bash");
            command
                .arg(
                    Path::new(env!("CARGO_MANIFEST_DIR"))
                        .join("scripts/install-linux-automation.sh"),
                )
                .arg("--status")
                .arg(case_path);
        }
    }
    #[cfg(target_os = "macos")]
    {
        let contents = executable
            .parent()
            .and_then(Path::parent)
            .ok_or_else(|| "app executable is not inside an application bundle".to_string())?;
        let packaged_installer = contents.join("Resources/install-macos-automation.sh");
        let installer = if packaged_installer.is_file() {
            packaged_installer
        } else {
            Path::new(env!("CARGO_MANIFEST_DIR")).join("scripts/install-macos-automation.sh")
        };
        command = Command::new("bash");
        command.arg(installer).arg("--status").arg(case_path);
    }
    #[cfg(not(any(target_os = "linux", target_os = "macos")))]
    {
        let _ = (executable, case_path);
        return Err("scheduled SQL automation is supported on Linux and macOS".into());
    }
    let output = command
        .output()
        .map_err(|error| format!("could not check schedule status: {error}"))?;
    let stdout = String::from_utf8_lossy(&output.stdout).trim().to_string();
    let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
    if output.status.success() {
        Ok(if stdout.is_empty() {
            "SQL AUTOMATION SCHEDULE STATUS UNAVAILABLE".into()
        } else {
            stdout
        })
    } else {
        Err(if stderr.is_empty() {
            format!("schedule status command exited with {}", output.status)
        } else {
            stderr
        })
    }
}

fn schedule_cadence_from_status(message: &str) -> Option<&'static str> {
    let message = message.to_ascii_lowercase();
    if message.contains("every 15 minutes") {
        Some("15m")
    } else if message.contains("hourly") {
        Some("hourly")
    } else if message.contains("daily") {
        Some("daily")
    } else if message.contains("weekly") {
        Some("weekly")
    } else if message.contains("monthly") {
        Some("monthly")
    } else {
        None
    }
}

fn schedule_dispatch_summary_from_status(message: &str) -> Option<(String, String, String)> {
    let status_line = message.lines().find(|line| {
        line.starts_with("Arch Notebook SQL schedule for ")
            || line.starts_with("Legacy Arch Notebook SQL schedule: ")
    })?;
    let state = status_line
        .split_once(": ")
        .and_then(|(_, schedule)| {
            let (cadence, state) = schedule.split_once("; ")?;
            (!cadence.contains(';')).then_some(state)
        })
        .and_then(|state| state.strip_suffix('.'))
        .unwrap_or("status unavailable")
        .to_owned();
    let dispatch_time = |prefix: &str, unavailable: &str| {
        message
            .lines()
            .find_map(|line| line.strip_prefix(prefix))
            .filter(|value| *value != unavailable)
            .unwrap_or(unavailable)
            .to_owned()
    };
    Some((
        state,
        dispatch_time("Last timer dispatch: ", "not recorded"),
        dispatch_time("Next timer dispatch: ", "not scheduled"),
    ))
}

fn schedule_check_result(message: &str) -> AutomationScheduleResult {
    let Some((state, _, _)) = schedule_dispatch_summary_from_status(message) else {
        return AutomationScheduleResult::Warning;
    };
    if matches!(state.as_str(), "active and enabled" | "loaded") {
        AutomationScheduleResult::Pass
    } else {
        AutomationScheduleResult::Warning
    }
}

fn schedule_chart_export_dir_from_status(message: &str) -> Option<String> {
    message.lines().find_map(|line| {
        let value = line.strip_prefix("Chart CSV export directory: ")?;
        Some(if value == "disabled" {
            String::new()
        } else {
            value.to_owned()
        })
    })
}

fn schedule_install_preflight_requires_usable_from_status(message: &str) -> Option<bool> {
    message.lines().find_map(|line| {
        match line.strip_prefix("Schedule install preflight requires usable connections: ")? {
            "true" => Some(true),
            "false" => Some(false),
            _ => None,
        }
    })
}

fn schedule_time_from_status(message: &str) -> Option<String> {
    message
        .lines()
        .find_map(|line| line.strip_prefix("Schedule time: ").map(str::to_owned))
        .filter(|value| valid_schedule_time(value))
}

fn schedule_month_day_from_status(message: &str) -> Option<u8> {
    message
        .lines()
        .find_map(|line| line.strip_prefix("Schedule day: ")?.parse().ok())
        .filter(|day| (1..=28).contains(day))
}

fn schedule_weekday_name(weekday: u8) -> Option<&'static str> {
    [
        "Sunday",
        "Monday",
        "Tuesday",
        "Wednesday",
        "Thursday",
        "Friday",
        "Saturday",
    ]
    .get(weekday as usize)
    .copied()
}

fn schedule_weekday_from_status(message: &str) -> Option<u8> {
    let weekday = message
        .lines()
        .find_map(|line| line.strip_prefix("Schedule weekday: "))?;
    (0..=6).find(|index| {
        schedule_weekday_name(*index).is_some_and(|name| name.eq_ignore_ascii_case(weekday))
    })
}

fn valid_schedule_time(value: &str) -> bool {
    let Some((hour, minute)) = value.split_once(':') else {
        return false;
    };
    hour.len() == 2
        && minute.len() == 2
        && hour.parse::<u8>().is_ok_and(|hour| hour < 24)
        && minute.parse::<u8>().is_ok_and(|minute| minute < 60)
}

fn preflight_automation_jobs_command(
    case_path: &Path,
    job_ids: &[Uuid],
    parameter_overrides: &AutomationParameterOverrides,
    require_usable_connections: bool,
    require_unchanged_schema: bool,
    progress: &Arc<Mutex<String>>,
    cancel: &AtomicBool,
) -> Result<String, String> {
    let executable =
        env::current_exe().map_err(|error| format!("cannot locate app executable: {error}"))?;
    let mut command = Command::new(executable);
    command
        .arg("--check-enabled-job-queries")
        .arg(case_path)
        .arg("--progress")
        .arg("--json")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    if require_usable_connections {
        command.arg("--require-usable");
    }
    if require_unchanged_schema {
        command.arg("--require-unchanged-schema");
    }
    for job_id in job_ids {
        command.arg("--job").arg(job_id.to_string());
    }
    for (name, value) in &parameter_overrides.global {
        command.arg("--param").arg(format!("{name}={value}"));
    }
    for (selector, name, value) in &parameter_overrides.scoped {
        command
            .arg("--job-param")
            .arg(selector)
            .arg(format!("{name}={value}"));
    }
    let mut child = command
        .spawn()
        .map_err(|error| format!("could not start SQL query preflight: {error}"))?;
    let stdout = child.stdout.take();
    let stderr = child.stderr.take();
    let Some(stdout) = stdout else {
        let _ = child.kill();
        let _ = child.wait();
        return Err("SQL preflight output stream is unavailable".into());
    };
    let Some(stderr) = stderr else {
        let _ = child.kill();
        let _ = child.wait();
        return Err("SQL preflight error stream is unavailable".into());
    };
    let (stdout_sender, stdout_receiver) = mpsc::channel();
    let stdout_worker = thread::spawn(move || {
        let mut stdout_text = String::new();
        let result = BufReader::new(stdout)
            .read_to_string(&mut stdout_text)
            .map(|_| stdout_text)
            .map_err(|error| error.to_string());
        let _ = stdout_sender.send(result);
    });
    let stderr_progress = Arc::clone(progress);
    let stderr_worker = thread::spawn(move || {
        let mut stderr_text = String::new();
        for line in BufReader::new(stderr).lines() {
            let Ok(line) = line else {
                continue;
            };
            let progress_status = line
                .strip_prefix("ARCH_NOTEBOOK_PREFLIGHT_PROGRESS ")
                .or_else(|| line.strip_prefix("ARCH_NOTEBOOK_SQL_PROGRESS "));
            if let Some(status) = progress_status {
                if let Ok(mut current) = stderr_progress.lock() {
                    *current = status.to_owned();
                }
            } else {
                stderr_text.push_str(&line);
                stderr_text.push('\n');
            }
        }
        stderr_text
    });
    let mut cancellation_checked = false;
    let mut was_cancelled = false;
    let status = loop {
        if cancel.load(Ordering::Acquire) && !cancellation_checked {
            was_cancelled = child.kill().is_ok();
            cancellation_checked = true;
        }
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) => thread::sleep(Duration::from_millis(50)),
            Err(error) => {
                let _ = child.kill();
                let _ = child.wait();
                let _ = stdout_worker.join();
                let _ = stderr_worker.join();
                return Err(format!("could not wait for SQL query preflight: {error}"));
            }
        }
    };
    let stdout_report = match stdout_receiver.recv() {
        Ok(Ok(report)) => report,
        Ok(Err(error)) => {
            let _ = stdout_worker.join();
            let _ = stderr_worker.join();
            return Err(format!("SQL preflight output could not be read: {error}"));
        }
        Err(_) => {
            let _ = stdout_worker.join();
            let _ = stderr_worker.join();
            return Err("SQL preflight output stream stopped unexpectedly".into());
        }
    };
    let _ = stdout_worker.join();
    let stderr = stderr_worker
        .join()
        .unwrap_or_else(|_| "SQL preflight error stream stopped unexpectedly".to_owned());
    if was_cancelled {
        return Err("cancelled by analyst".into());
    }
    if let Ok(result) = serde_json::from_str::<serde_json::Value>(&stdout_report) {
        let succeeded = result["ok"].as_bool().unwrap_or_else(|| status.success());
        let summary = serde_json::to_string_pretty(&result).unwrap_or(stdout_report);
        let mut report = format!(
            "SQL PREFLIGHT {}\n{summary}",
            if succeeded { "PASSED" } else { "NEEDS REVIEW" }
        );
        if !stderr.trim().is_empty() {
            report.push_str("\n\nSQL PREFLIGHT DIAGNOSTICS\n");
            report.push_str(stderr.trim());
        }
        return Ok(report);
    }
    let mut report = stdout_report;
    if !stderr.trim().is_empty() {
        if !report.is_empty() {
            report.push('\n');
        }
        report.push_str(stderr.trim());
    }
    if status.success() {
        Ok(if report.is_empty() {
            "ENABLED SQL JOBS PASSED PREFLIGHT".into()
        } else {
            report
        })
    } else {
        Err(if report.is_empty() {
            format!("SQL preflight exited with {status}")
        } else {
            report
        })
    }
}

struct SqlQueryDeadline {
    cancel: mpsc::Sender<()>,
    worker: Option<thread::JoinHandle<()>>,
    expired: Arc<AtomicBool>,
    cancellation_requested: Arc<AtomicBool>,
}

impl SqlQueryDeadline {
    fn new(
        interrupt: InterruptHandle,
        cancellation_requested: Arc<AtomicBool>,
        timeout_minutes: u16,
    ) -> Result<Self, String> {
        Self::with_timeout(
            interrupt,
            cancellation_requested,
            Duration::from_secs(u64::from(timeout_minutes) * 60),
        )
    }

    fn with_timeout(
        interrupt: InterruptHandle,
        cancellation_requested: Arc<AtomicBool>,
        timeout: Duration,
    ) -> Result<Self, String> {
        let (cancel, cancelled) = mpsc::channel();
        let expired = Arc::new(AtomicBool::new(false));
        let worker_expired = Arc::clone(&expired);
        let worker_cancellation = Arc::clone(&cancellation_requested);
        let worker = thread::Builder::new()
            .name("arch-notebook-sql-deadline".into())
            .spawn(move || {
                let deadline = Instant::now() + timeout;
                loop {
                    if worker_cancellation.load(Ordering::Acquire) {
                        interrupt.interrupt();
                        break;
                    }
                    let remaining = deadline.saturating_duration_since(Instant::now());
                    if remaining.is_zero() {
                        worker_expired.store(true, Ordering::Release);
                        interrupt.interrupt();
                        break;
                    }
                    match cancelled.recv_timeout(remaining.min(Duration::from_millis(100))) {
                        Ok(()) | Err(mpsc::RecvTimeoutError::Disconnected) => break,
                        Err(mpsc::RecvTimeoutError::Timeout) => {}
                    }
                }
            })
            .map_err(|error| format!("could not start SQL timeout monitor: {error}"))?;
        Ok(Self {
            cancel,
            worker: Some(worker),
            expired,
            cancellation_requested,
        })
    }

    fn expired(&self) -> bool {
        self.expired.load(Ordering::Acquire)
    }

    fn cancelled(&self) -> bool {
        self.cancellation_requested.load(Ordering::Acquire)
    }
}

impl Drop for SqlQueryDeadline {
    fn drop(&mut self) {
        let _ = self.cancel.send(());
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}

#[derive(Clone, Serialize, Deserialize)]
struct Entity {
    id: Uuid,
    name: String,
    kind: String,
    #[serde(default)]
    representation: EntityRepresentation,
    detail: String,
    #[serde(default)]
    attributes: Vec<(String, String)>,
    #[serde(default)]
    sql_attribute_values: Vec<(String, String, String)>,
    #[serde(default)]
    sql_attribute_baselines: Vec<(String, Option<String>)>,
    #[serde(default)]
    aliases: Vec<String>,
    #[serde(default)]
    external_ids: Vec<(String, String)>,
    #[serde(default)]
    merged_records: Vec<MergedEntityRecord>,
    x: f32,
    y: f32,
    #[serde(default)]
    position_locked: bool,
    color: [u8; 3],
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum EntityRepresentation {
    #[default]
    Icon,
    ThemeLine,
    EventFrame,
    Box,
    Circle,
    TextBlock,
}

impl EntityRepresentation {
    fn label(self) -> &'static str {
        match self {
            Self::Icon => "Icon",
            Self::ThemeLine => "Theme line",
            Self::EventFrame => "Event frame",
            Self::Box => "Box",
            Self::Circle => "Circle",
            Self::TextBlock => "Text block",
        }
    }

    fn parse(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "icon" => Some(Self::Icon),
            "theimeline" | "theme_line" | "theme line" => Some(Self::ThemeLine),
            "eventframe" | "event_frame" | "event frame" => Some(Self::EventFrame),
            "box" => Some(Self::Box),
            "circle" => Some(Self::Circle),
            "textblock" | "text_block" | "text block" => Some(Self::TextBlock),
            _ => None,
        }
    }
}

#[derive(Clone, Serialize, Deserialize)]
struct MergedEntityRecord {
    id: Uuid,
    name: String,
    kind: String,
    detail: String,
    attributes: Vec<(String, String)>,
    #[serde(default)]
    sql_attribute_values: Vec<(String, String, String)>,
    #[serde(default)]
    sql_attribute_baselines: Vec<(String, Option<String>)>,
}

#[derive(Clone, Serialize, Deserialize, PartialEq)]
struct Link {
    from: Uuid,
    to: Uuid,
    #[serde(default)]
    connection_id: String,
    label: String,
    date: String,
    confidence: u8,
    directed: bool,
    notes: String,
    #[serde(default)]
    source_notes: String,
    #[serde(default)]
    source_reference: String,
    #[serde(default)]
    ingest_source: Option<String>,
    #[serde(default)]
    attributes: Vec<(String, String)>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct NetworkAnalysisMethodCard {
    entity_count: usize,
    isolate_count: usize,
    relationship_record_count: usize,
    directed_record_count: usize,
    undirected_record_count: usize,
    unique_endpoint_pair_count: usize,
    repeated_endpoint_pair_record_count: usize,
    missing_endpoint_record_count: usize,
    timeline_recognized_date_count: usize,
    blank_date_count: usize,
    unrecognized_date_count: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct CommunityAnalysis {
    groups: Vec<Vec<Uuid>>,
    /// Successively coarser modularity partitions, each represented as groups
    /// of indexes into `groups` so the graph can switch levels without
    /// duplicating source entity IDs.
    hierarchy_levels: Vec<Vec<Vec<usize>>>,
    /// Directed Leichtâ€“Newman modularity Q for each hierarchy partition,
    /// scaled to millionths and evaluated on the source distinct-arc graph.
    hierarchy_directed_modularity_micros: Vec<Option<i32>>,
    /// Complete distinct-pair neighbors per quotient vertex and hierarchy
    /// level, derived once to bound frame-time topology coarsening work.
    hierarchy_neighbors: Vec<Vec<Vec<usize>>>,
    /// Complete relationship aggregates for each hierarchy quotient edge.
    /// These let screen compression draw exact contracted edges without
    /// scanning or truncating the paginated base interaction list per frame.
    hierarchy_interactions: Vec<Vec<HierarchyInteractionSummary>>,
    /// Degree volume contributed by pairs internal to each quotient vertex.
    /// Each unique undirected pair contributes two, matching modularity's
    /// self-loop degree convention.
    hierarchy_internal_volumes: Vec<Vec<usize>>,
    /// Source relationship record counts already internal to each hierarchy
    /// vertex, split by directed and undirected records. These are distinct
    /// from cross-vertex ties later folded by screen-space compression.
    hierarchy_internal_record_counts: Vec<Vec<(usize, usize)>>,
    /// Directed out-strength for relationship records internal to each
    /// quotient vertex. Used by directed modularity screen contractions.
    hierarchy_internal_out_volumes: Vec<Vec<usize>>,
    /// Directed in-strength for relationship records internal to each
    /// quotient vertex. Used by directed modularity screen contractions.
    hierarchy_internal_in_volumes: Vec<Vec<usize>>,
    /// Core number for each quotient vertex at each hierarchy level. The
    /// maximum non-trivial k-core is kept explicit during screen compression
    /// so the dense structural backbone is not collapsed into one mark.
    hierarchy_core_numbers: Vec<Vec<usize>>,
    /// Rank of the strongest proxy descendant for each hierarchy vertex.
    /// Prepared with the hierarchy so frame-time screen compression does not
    /// scan every entity-level proxy or perform per-proxy UUID lookups.
    hierarchy_proxy_representative_ranks: Vec<Vec<Option<usize>>>,
    /// Rank of each hierarchy vertex by sampled directed betweenness.
    /// Prepared off the render path so screen compression can retain brokerage
    /// vertices before merging without recalculating centrality every frame.
    hierarchy_betweenness_representative_ranks: Vec<Vec<Option<usize>>>,
    /// Quotient bridge edges by hierarchy level. These graph cuts remain
    /// visible when screen-space coarsening merges other connected vertices.
    hierarchy_bridges: Vec<HashSet<(usize, usize)>>,
    /// Every exact two-edge-cut member at each hierarchy level.
    hierarchy_two_edge_cut_edges: Vec<HashSet<(usize, usize)>>,
    /// Sparse cut-pair members, where each member has exactly one partner;
    /// these constrain screen-space contraction without freezing broad cut
    /// classes such as a simple cycle.
    hierarchy_two_edge_cut_merge_guard_edges: Vec<HashSet<(usize, usize)>>,
    /// Quotient articulation vertices by hierarchy level. Removing one
    /// disconnects its component, so screen-space coarsening keeps it explicit.
    hierarchy_articulation_vertices: Vec<HashSet<usize>>,
    community_by_entity: HashMap<Uuid, usize>,
    interactions: Vec<CommunityInteraction>,
    cross_community_record_count: usize,
    proxies: Vec<CommunityProxy>,
    betweenness_source_count: usize,
    proxy_entity_ids: HashSet<Uuid>,
    proxy_counts_by_community: Vec<usize>,
    articulation_points: HashMap<Uuid, usize>,
    articulation_counts_by_community: Vec<usize>,
    /// Normalized quotient-graph positions, indexed by community id and
    /// computed off the UI thread without changing source entity positions.
    quotient_positions: Vec<(u16, u16)>,
    /// Independently computed weighted graph layouts for each modularity level.
    hierarchy_positions: Vec<Vec<(u16, u16)>>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct CommunityProxy {
    entity_id: Uuid,
    distinct_neighbor_entities: usize,
    distinct_community_contacts: usize,
    distinct_out_neighbor_entities: usize,
    distinct_in_neighbor_entities: usize,
    distinct_out_community_contacts: usize,
    distinct_in_community_contacts: usize,
    /// Participation coefficient Ã— 1000, computed from distinct neighbors
    /// across all detected communities (including the entity's own group).
    participation_coefficient_milli: u16,
    /// Normalized undirected betweenness Ã— 1e9 on distinct endpoint pairs.
    /// Exact for graphs up to 64 vertices; otherwise a deterministic
    /// UUID-spaced 64-source Brandes estimate.
    betweenness_nano: u32,
    /// Normalized directed betweenness Ã— 1e9 on distinct directed arcs.
    /// Directional paths follow link orientation; undirected links contribute
    /// reciprocal arcs. Uses the same deterministic source sample as above.
    directed_betweenness_nano: u32,
    relationship_record_count: usize,
}

fn participation_coefficient_milli<I>(neighbor_communities: I) -> u16
where
    I: IntoIterator<Item = usize>,
{
    let mut neighbors_by_community = HashMap::<usize, u128>::new();
    let mut degree = 0_u128;
    for community in neighbor_communities {
        *neighbors_by_community.entry(community).or_default() += 1;
        degree += 1;
    }
    if degree == 0 {
        return 0;
    }
    let within_community_pairs: u128 = neighbors_by_community
        .values()
        .map(|count| count * count)
        .sum();
    let total_pairs = degree * degree;
    let rounded_concentration = within_community_pairs
        .saturating_mul(1000)
        .saturating_add(total_pairs / 2)
        / total_pairs;
    let coefficient_milli = 1000_u128.saturating_sub(rounded_concentration);
    coefficient_milli.min(1000) as u16
}

const BETWEENNESS_SOURCE_LIMIT: usize = 64;
const BETWEENNESS_NANO_SCALE: f64 = 1_000_000_000.0;

/// Compute normalized vertex betweenness on a directed or undirected simple
/// graph. For an undirected graph, callers provide reciprocal adjacency arcs.
/// All-source Brandes is exact for up to 64 vertices; larger inputs use 64
/// deterministic, evenly spaced pivot sources. Scores are scaled to 1e9.
fn approximate_betweenness_nano(neighbors: &[Vec<usize>]) -> (Vec<u32>, usize) {
    let node_count = neighbors.len();
    if node_count < 3 {
        return (vec![0; node_count], node_count);
    }
    let source_count = node_count.min(BETWEENNESS_SOURCE_LIMIT);
    let mut centrality = vec![0.0f64; node_count];
    let mut predecessors = vec![Vec::<usize>::new(); node_count];
    let mut distance = vec![usize::MAX; node_count];
    let mut log_path_count = vec![f64::NEG_INFINITY; node_count];
    let mut dependency = vec![0.0f64; node_count];
    let mut queue = Vec::with_capacity(node_count);
    let mut stack = Vec::with_capacity(node_count);

    for sample in 0..source_count {
        let source = sample * node_count / source_count;
        for prior in &mut predecessors {
            prior.clear();
        }
        distance.fill(usize::MAX);
        log_path_count.fill(f64::NEG_INFINITY);
        dependency.fill(0.0);
        queue.clear();
        stack.clear();
        distance[source] = 0;
        log_path_count[source] = 0.0;
        queue.push(source);

        let mut queue_head = 0;
        while queue_head < queue.len() {
            let vertex = queue[queue_head];
            queue_head += 1;
            stack.push(vertex);
            let next_distance = distance[vertex] + 1;
            for &neighbor in &neighbors[vertex] {
                if neighbor >= node_count || neighbor == vertex {
                    continue;
                }
                if distance[neighbor] == usize::MAX {
                    distance[neighbor] = next_distance;
                    queue.push(neighbor);
                }
                if distance[neighbor] == next_distance {
                    predecessors[neighbor].push(vertex);
                    let prior_log_count = log_path_count[neighbor];
                    let source_log_count = log_path_count[vertex];
                    if prior_log_count == f64::NEG_INFINITY {
                        log_path_count[neighbor] = source_log_count;
                    } else {
                        let maximum = prior_log_count.max(source_log_count);
                        log_path_count[neighbor] = maximum
                            + ((prior_log_count - maximum).exp()
                                + (source_log_count - maximum).exp())
                            .ln();
                    }
                }
            }
        }

        while let Some(vertex) = stack.pop() {
            for &predecessor in &predecessors[vertex] {
                let path_share = (log_path_count[predecessor] - log_path_count[vertex]).exp();
                dependency[predecessor] += path_share * (1.0 + dependency[vertex]);
            }
            if vertex != source {
                centrality[vertex] += dependency[vertex];
            }
        }
    }

    // Brandes dependency sums count each undirected pair from both source
    // directions. This factor both halves that sum and estimates all sources
    // from the deterministic sample before standard [0, 1] normalization.
    let normalization = node_count as f64
        / (source_count as f64 * (node_count - 1) as f64 * (node_count - 2) as f64);
    let scores = centrality
        .into_iter()
        .map(|sum| {
            (sum * normalization * BETWEENNESS_NANO_SCALE)
                .round()
                .clamp(0.0, BETWEENNESS_NANO_SCALE) as u32
        })
        .collect();
    (scores, source_count)
}

fn approximate_undirected_betweenness_nano(neighbors: &[Vec<usize>]) -> (Vec<u32>, usize) {
    approximate_betweenness_nano(neighbors)
}

/// Rank hierarchy vertices by sampled directed betweenness before graph
/// rendering. These ranks are used as a bounded set of screen-compression
/// anchors; computing them here keeps graph traversal out of the UI frame.
fn hierarchy_directed_betweenness_ranks(
    hierarchy_interactions: &[Vec<HierarchyInteractionSummary>],
    hierarchy_vertex_counts: &[usize],
) -> Vec<Vec<Option<usize>>> {
    const MAX_HIERARCHY_CENTRALITY_WORK: usize = 350_000_000;
    hierarchy_interactions
        .iter()
        .zip(hierarchy_vertex_counts)
        .map(|(summaries, &vertex_count)| {
            if dense_screen_centrality_source_work_bound(vertex_count, summaries.len())
                > MAX_HIERARCHY_CENTRALITY_WORK
            {
                return vec![None; vertex_count];
            }
            let mut outgoing = vec![Vec::new(); vertex_count];
            for summary in summaries {
                if summary.first_community >= vertex_count
                    || summary.second_community >= vertex_count
                    || summary.first_community == summary.second_community
                {
                    continue;
                }
                let has_structural_tie = summary.distinct_endpoint_pair_count > 0
                    || summary.relationship_record_count > 0;
                let has_direction = summary.distinct_first_to_second_arc_count > 0
                    || summary.distinct_second_to_first_arc_count > 0
                    || summary.first_to_second_record_count > 0
                    || summary.second_to_first_record_count > 0
                    || summary.undirected_record_count > 0;
                if has_structural_tie && !has_direction {
                    return vec![None; vertex_count];
                }
                if summary.distinct_first_to_second_arc_count > 0
                    || summary.first_to_second_record_count > 0
                    || summary.undirected_record_count > 0
                {
                    outgoing[summary.first_community].push(summary.second_community);
                }
                if summary.distinct_second_to_first_arc_count > 0
                    || summary.second_to_first_record_count > 0
                    || summary.undirected_record_count > 0
                {
                    outgoing[summary.second_community].push(summary.first_community);
                }
            }
            for neighbors in &mut outgoing {
                neighbors.sort_unstable();
                neighbors.dedup();
            }
            let (scores, _) = approximate_betweenness_nano(&outgoing);
            let mut order: Vec<_> = (0..vertex_count).collect();
            order.sort_unstable_by(|first, second| {
                scores[*second]
                    .cmp(&scores[*first])
                    .then_with(|| first.cmp(second))
            });
            let mut ranks = vec![None; vertex_count];
            for (rank, vertex) in order.into_iter().enumerate() {
                if scores[vertex] > 0 {
                    ranks[vertex] = Some(rank);
                }
            }
            ranks
        })
        .collect()
}

fn community_proxy_order(first: &CommunityProxy, second: &CommunityProxy) -> std::cmp::Ordering {
    second
        .directed_betweenness_nano
        .cmp(&first.directed_betweenness_nano)
        .then_with(|| second.betweenness_nano.cmp(&first.betweenness_nano))
        .then_with(|| {
            second
                .distinct_out_community_contacts
                .max(second.distinct_in_community_contacts)
                .cmp(
                    &first
                        .distinct_out_community_contacts
                        .max(first.distinct_in_community_contacts),
                )
        })
        .then_with(|| {
            second
                .distinct_out_community_contacts
                .saturating_add(second.distinct_in_community_contacts)
                .cmp(
                    &first
                        .distinct_out_community_contacts
                        .saturating_add(first.distinct_in_community_contacts),
                )
        })
        .then_with(|| {
            second
                .participation_coefficient_milli
                .cmp(&first.participation_coefficient_milli)
        })
        .then_with(|| {
            second
                .distinct_community_contacts
                .cmp(&first.distinct_community_contacts)
        })
        .then_with(|| {
            second
                .distinct_out_neighbor_entities
                .max(second.distinct_in_neighbor_entities)
                .cmp(
                    &first
                        .distinct_out_neighbor_entities
                        .max(first.distinct_in_neighbor_entities),
                )
        })
        .then_with(|| {
            second
                .distinct_neighbor_entities
                .cmp(&first.distinct_neighbor_entities)
        })
        .then_with(|| {
            second
                .relationship_record_count
                .cmp(&first.relationship_record_count)
        })
        .then_with(|| first.entity_id.cmp(&second.entity_id))
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct CommunityInteraction {
    first_community: usize,
    second_community: usize,
    relationship_record_count: usize,
    first_to_second_record_count: usize,
    second_to_first_record_count: usize,
    undirected_record_count: usize,
    distinct_endpoint_pair_count: usize,
    /// Unique directed arcs, including reciprocal arcs induced by undirected
    /// records, oriented from `first_community` toward `second_community`.
    distinct_first_to_second_arc_count: usize,
    distinct_second_to_first_arc_count: usize,
    link_indices: Vec<usize>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct HierarchyInteractionSummary {
    first_community: usize,
    second_community: usize,
    relationship_record_count: usize,
    first_to_second_record_count: usize,
    second_to_first_record_count: usize,
    undirected_record_count: usize,
    distinct_endpoint_pair_count: usize,
    /// Unique ordered arcs in this hierarchy direction, with undirected
    /// reciprocal arcs included and duplicate records collapsed.
    distinct_first_to_second_arc_count: usize,
    distinct_second_to_first_arc_count: usize,
    source_interaction_count: usize,
    /// Distinct-pair weight is below the mean incident tie weight at both ends.
    is_low_relative_strength: bool,
    /// This quotient edge is one member of a detected two-edge cut pair.
    is_two_edge_cut: bool,
    /// This edge has exactly one cut-pair partner and constrains screen merge.
    is_merge_guard_two_edge_cut: bool,
    two_edge_cut_scan_status: TwoEdgeCutScanStatus,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum TwoEdgeCutScanStatus {
    #[default]
    NotComputed,
    Complete,
    PartialAlgorithmInvariant,
}

#[derive(Debug, Default)]
struct QuotientTwoEdgeCutScan {
    cut_edges: HashSet<(usize, usize)>,
    merge_guard_edges: HashSet<(usize, usize)>,
    status: TwoEdgeCutScanStatus,
}

fn build_hierarchy_interactions(
    interactions: &[CommunityInteraction],
    hierarchy_levels: &[Vec<Vec<usize>>],
    base_community_count: usize,
) -> (Vec<Vec<HierarchyInteractionSummary>>, Vec<Vec<Vec<usize>>>) {
    let mut summaries_by_level = Vec::with_capacity(hierarchy_levels.len());
    let mut neighbors_by_level = Vec::with_capacity(hierarchy_levels.len());

    for level_groups in hierarchy_levels {
        let mut base_to_level = vec![None; base_community_count];
        for (level_community, base_communities) in level_groups.iter().enumerate() {
            for &base_community in base_communities {
                if let Some(slot) = base_to_level.get_mut(base_community) {
                    *slot = Some(level_community);
                }
            }
        }

        let mut summaries = HashMap::<(usize, usize), HierarchyInteractionSummary>::new();
        for interaction in interactions {
            if interaction.distinct_endpoint_pair_count == 0 {
                continue;
            }
            let (Some(Some(first)), Some(Some(second))) = (
                base_to_level.get(interaction.first_community),
                base_to_level.get(interaction.second_community),
            ) else {
                continue;
            };
            let (
                pair,
                first_to_second,
                second_to_first,
                distinct_first_to_second,
                distinct_second_to_first,
            ) = if first <= second {
                (
                    (*first, *second),
                    interaction.first_to_second_record_count,
                    interaction.second_to_first_record_count,
                    interaction.distinct_first_to_second_arc_count,
                    interaction.distinct_second_to_first_arc_count,
                )
            } else {
                (
                    (*second, *first),
                    interaction.second_to_first_record_count,
                    interaction.first_to_second_record_count,
                    interaction.distinct_second_to_first_arc_count,
                    interaction.distinct_first_to_second_arc_count,
                )
            };
            let summary = summaries
                .entry(pair)
                .or_insert_with(|| HierarchyInteractionSummary {
                    first_community: pair.0,
                    second_community: pair.1,
                    ..Default::default()
                });
            summary.relationship_record_count += interaction.relationship_record_count;
            summary.first_to_second_record_count += first_to_second;
            summary.second_to_first_record_count += second_to_first;
            summary.undirected_record_count += interaction.undirected_record_count;
            summary.distinct_endpoint_pair_count += interaction.distinct_endpoint_pair_count;
            summary.distinct_first_to_second_arc_count += distinct_first_to_second;
            summary.distinct_second_to_first_arc_count += distinct_second_to_first;
            summary.source_interaction_count += 1;
        }

        let mut level_summaries: Vec<_> = summaries.into_values().collect();
        level_summaries
            .sort_unstable_by_key(|summary| (summary.first_community, summary.second_community));
        let mut neighbors = vec![Vec::new(); level_groups.len()];
        let mut incident_strength = vec![0_u128; level_groups.len()];
        let mut incident_tie_count = vec![0_usize; level_groups.len()];
        for summary in &level_summaries {
            if summary.first_community != summary.second_community {
                neighbors[summary.first_community].push(summary.second_community);
                neighbors[summary.second_community].push(summary.first_community);
                let weight = summary.distinct_endpoint_pair_count as u128;
                incident_strength[summary.first_community] += weight;
                incident_strength[summary.second_community] += weight;
                incident_tie_count[summary.first_community] += 1;
                incident_tie_count[summary.second_community] += 1;
            }
        }
        for summary in &mut level_summaries {
            if summary.first_community == summary.second_community {
                continue;
            }
            let weight = summary.distinct_endpoint_pair_count as u128;
            let first_average = incident_strength[summary.first_community];
            let first_ties = incident_tie_count[summary.first_community] as u128;
            let second_average = incident_strength[summary.second_community];
            let second_ties = incident_tie_count[summary.second_community] as u128;
            summary.is_low_relative_strength =
                weight * first_ties < first_average && weight * second_ties < second_average;
        }
        let two_edge_cut_scan = quotient_graph_two_edge_cut_edges(&neighbors);
        for summary in &mut level_summaries {
            let edge = (summary.first_community, summary.second_community);
            summary.is_two_edge_cut = two_edge_cut_scan.cut_edges.contains(&edge);
            summary.is_merge_guard_two_edge_cut =
                two_edge_cut_scan.merge_guard_edges.contains(&edge);
            summary.two_edge_cut_scan_status = two_edge_cut_scan.status;
        }
        for adjacent in &mut neighbors {
            adjacent.sort_unstable();
        }
        summaries_by_level.push(level_summaries);
        neighbors_by_level.push(neighbors);
    }

    (summaries_by_level, neighbors_by_level)
}

fn community_interaction_topology_order(
    first: &CommunityInteraction,
    second: &CommunityInteraction,
) -> std::cmp::Ordering {
    second
        .distinct_endpoint_pair_count
        .cmp(&first.distinct_endpoint_pair_count)
        .then_with(|| {
            second
                .relationship_record_count
                .cmp(&first.relationship_record_count)
        })
        .then_with(|| first.first_community.cmp(&second.first_community))
        .then_with(|| first.second_community.cmp(&second.second_community))
}

fn prioritize_hierarchy_bridge_interactions(
    interactions: &mut [CommunityInteraction],
    hierarchy_levels: &[Vec<Vec<usize>>],
    hierarchy_bridges: &[HashSet<(usize, usize)>],
    hierarchy_interactions: &[Vec<HierarchyInteractionSummary>],
    base_community_count: usize,
) {
    let mut bridge_interactions = HashSet::new();
    let mut two_edge_cut_interactions = HashSet::new();
    let mut low_strength_interactions = HashSet::new();
    for (level_index, level_groups) in hierarchy_levels.iter().enumerate() {
        let bridges = hierarchy_bridges.get(level_index);
        let low_strength_edges: HashSet<_> = hierarchy_interactions
            .get(level_index)
            .into_iter()
            .flatten()
            .filter(|summary| {
                summary.first_community != summary.second_community
                    && summary.is_low_relative_strength
            })
            .map(|summary| (summary.first_community, summary.second_community))
            .collect();
        let two_edge_cut_edges: HashSet<_> = hierarchy_interactions
            .get(level_index)
            .into_iter()
            .flatten()
            .filter(|summary| {
                summary.first_community != summary.second_community && summary.is_two_edge_cut
            })
            .map(|summary| (summary.first_community, summary.second_community))
            .collect();
        let mut base_to_level = vec![None; base_community_count];
        for (level_community, base_communities) in level_groups.iter().enumerate() {
            for &base_community in base_communities {
                if let Some(slot) = base_to_level.get_mut(base_community) {
                    *slot = Some(level_community);
                }
            }
        }
        for interaction in interactions.iter() {
            let (Some(Some(first)), Some(Some(second))) = (
                base_to_level.get(interaction.first_community),
                base_to_level.get(interaction.second_community),
            ) else {
                continue;
            };
            if first == second {
                continue;
            }
            let level_edge = if first < second {
                (*first, *second)
            } else {
                (*second, *first)
            };
            let base_edge = if interaction.first_community < interaction.second_community {
                (interaction.first_community, interaction.second_community)
            } else {
                (interaction.second_community, interaction.first_community)
            };
            if bridges.is_some_and(|bridges| bridges.contains(&level_edge)) {
                bridge_interactions.insert(base_edge);
            }
            if low_strength_edges.contains(&level_edge) {
                low_strength_interactions.insert(base_edge);
            }
            if two_edge_cut_edges.contains(&level_edge) {
                two_edge_cut_interactions.insert(base_edge);
            }
        }
    }
    interactions.sort_by(|first, second| {
        let first_edge = if first.first_community < first.second_community {
            (first.first_community, first.second_community)
        } else {
            (first.second_community, first.first_community)
        };
        let second_edge = if second.first_community < second.second_community {
            (second.first_community, second.second_community)
        } else {
            (second.second_community, second.first_community)
        };
        bridge_interactions
            .contains(&second_edge)
            .cmp(&bridge_interactions.contains(&first_edge))
            .then_with(|| {
                two_edge_cut_interactions
                    .contains(&second_edge)
                    .cmp(&two_edge_cut_interactions.contains(&first_edge))
            })
            .then_with(|| {
                low_strength_interactions
                    .contains(&second_edge)
                    .cmp(&low_strength_interactions.contains(&first_edge))
            })
            .then_with(|| community_interaction_topology_order(first, second))
    });
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct MostConnectedRankingEntry {
    entity_id: Uuid,
    entity_name: String,
    count: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct MostConnectedCacheKey {
    chart_id: Uuid,
    graph_revision: u64,
    measure: MostConnectedMeasure,
    relationship_filter: Option<String>,
}

#[derive(Clone, Copy)]
struct AsciiCaseInsensitive<'a>(&'a str);

impl PartialEq for AsciiCaseInsensitive<'_> {
    fn eq(&self, other: &Self) -> bool {
        self.0.eq_ignore_ascii_case(other.0)
    }
}

impl Eq for AsciiCaseInsensitive<'_> {}

impl Hash for AsciiCaseInsensitive<'_> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.0.len().hash(state);
        let mut folded = [0_u8; 128];
        for chunk in self.0.as_bytes().chunks(folded.len()) {
            for (output, input) in folded.iter_mut().zip(chunk) {
                *output = input.to_ascii_lowercase();
            }
            state.write(&folded[..chunk.len()]);
        }
    }
}

#[derive(Clone)]
struct MostConnectedAnalysisCache {
    key: MostConnectedCacheKey,
    relationship_types: Arc<Vec<String>>,
    ranking: Arc<Vec<MostConnectedRankingEntry>>,
}

struct MostConnectedWorkerLink {
    from: Uuid,
    to: Uuid,
    directed: bool,
    matches_relationship_filter: bool,
}

struct MostConnectedAnalysisWorkerResult {
    cache: MostConnectedAnalysisCache,
}

struct MostConnectedAnalysisWorker {
    key: MostConnectedCacheKey,
    cancel: Arc<AtomicBool>,
    receiver: Receiver<MostConnectedAnalysisWorkerResult>,
}

struct MostConnectedAnalysisSnapshot {
    key: MostConnectedCacheKey,
    relationship_types: Arc<Vec<String>>,
    entities: Vec<(Uuid, String)>,
    links: Vec<MostConnectedWorkerLink>,
    next_entity: usize,
    next_link: usize,
    accumulated_work: Duration,
}

struct ChartCreationOptionsCache {
    chart_id: Uuid,
    graph_revision: u64,
    entity_types: Arc<Vec<String>>,
    link_types: Arc<Vec<String>>,
    link_entities: Arc<Vec<ChartEntityOption>>,
    entity_ids: Arc<HashSet<Uuid>>,
    entity_label_indices: Arc<HashMap<Uuid, usize>>,
}

struct ChartCreationOptionsBuildState {
    chart_id: Uuid,
    graph_revision: u64,
    next_entity: usize,
    entity_types: Vec<String>,
    seen_entity_types: HashSet<String>,
    link_entities: Vec<ChartEntityOption>,
    entity_ids: HashSet<Uuid>,
    entity_label_indices: HashMap<Uuid, usize>,
    accumulated_work: Duration,
}

struct ChartRelationshipTypeBuildState {
    chart_id: Uuid,
    graph_revision: u64,
    active_template: Option<Uuid>,
    next_link: usize,
    link_types: Vec<String>,
    seen_link_type_hashes: HashMap<u64, Vec<usize>>,
    accumulated_work: Duration,
    defer_next_batch: bool,
}

fn push_unique_ascii_case_insensitive(
    values: &mut Vec<String>,
    indices_by_hash: &mut HashMap<u64, Vec<usize>>,
    candidate: &str,
) -> bool {
    let mut hasher = indices_by_hash.hasher().build_hasher();
    hasher.write_usize(candidate.len());
    for byte in candidate.bytes() {
        hasher.write_u8(byte.to_ascii_lowercase());
    }
    let bucket = indices_by_hash.entry(hasher.finish()).or_default();
    if bucket
        .iter()
        .any(|&index| values[index].eq_ignore_ascii_case(candidate))
    {
        return false;
    }
    bucket.push(values.len());
    values.push(candidate.to_owned());
    true
}

struct PathEntityCandidateCache {
    chart_id: Uuid,
    graph_revision: u64,
    query: String,
    candidates: Arc<Vec<(Uuid, String)>>,
    total_matches: usize,
    truncated: bool,
}

struct ThemeLineEventCache {
    chart_id: Uuid,
    graph_revision: u64,
    theme_line_entity_indices: Arc<Vec<usize>>,
    events_by_theme: Arc<HashMap<Uuid, Vec<Uuid>>>,
}

struct FocusedRouteCache {
    chart_id: Uuid,
    graph_revision: u64,
    path_link_indices: HashSet<usize>,
    source_focus: Option<String>,
    focus_group_revision: u64,
    route_indices: Arc<Vec<usize>>,
}

struct ChartEntityOption {
    id: Uuid,
    label: String,
    search_key: String,
}

fn matching_chart_entity_options<'a>(
    options: &'a [ChartEntityOption],
    query: &str,
    excluded_id: Option<Uuid>,
    limit: usize,
) -> Vec<&'a ChartEntityOption> {
    let query = query.trim().to_lowercase();
    options
        .iter()
        .filter(|option| {
            Some(option.id) != excluded_id
                && (query.is_empty() || option.search_key.contains(&query))
        })
        .take(limit.saturating_add(1))
        .collect()
}

struct ChartVectorGeometry {
    link_lanes: Vec<f32>,
    entity_positions: HashMap<Uuid, egui::Pos2>,
    route_lanes: Vec<f32>,
}

struct ChartEntityPositionCache {
    chart_id: Uuid,
    graph_revision: u64,
    viewport: egui::Rect,
    zoom: f32,
    pan: egui::Vec2,
    coordinates: ChartCoordinateMap,
    included_link_indices: Vec<usize>,
    positions: Arc<HashMap<Uuid, egui::Pos2>>,
    visible_entity_indices: Arc<Vec<usize>>,
    route_lanes: Arc<Vec<f32>>,
    dense_overview: Option<DenseEntityOverviewCache>,
}

#[derive(Clone)]
struct DenseEntityOverviewCache {
    selected_entity: Option<Uuid>,
    focus_group_revision: u64,
    overview: Arc<DenseEntityOverview>,
}

#[derive(Clone, PartialEq)]
struct ChartEntityPositionWorkerKey {
    chart_id: Uuid,
    graph_revision: u64,
    viewport: egui::Rect,
    zoom: f32,
    pan: egui::Vec2,
    coordinates: ChartCoordinateMap,
    included_link_indices: Vec<usize>,
}

struct ChartEntityPositionWorkerResult {
    key: ChartEntityPositionWorkerKey,
    positions: HashMap<Uuid, egui::Pos2>,
    entity_indices: HashMap<Uuid, usize>,
    visible_entity_indices: Vec<usize>,
    dense_overview: Option<(Option<Uuid>, Option<HashSet<Uuid>>, DenseEntityOverview)>,
}

#[derive(Clone, PartialEq, Eq)]
struct ChartEntityIndexWorkerKey {
    chart_id: Uuid,
    graph_revision: u64,
}

struct ChartEntityIndexWorkerResult {
    key: ChartEntityIndexWorkerKey,
    indices: HashMap<Uuid, usize>,
}

struct ChartEntityIndexWorker {
    key: ChartEntityIndexWorkerKey,
    receiver: Receiver<ChartEntityIndexWorkerResult>,
}

struct ChartEntityPositionWorker {
    key: ChartEntityPositionWorkerKey,
    cancel: Arc<AtomicBool>,
    receiver: Receiver<ChartEntityPositionWorkerResult>,
}

struct DenseEntityOverviewWorker {
    chart_id: Uuid,
    graph_revision: u64,
    selected_entity: Option<Uuid>,
    focus_group_revision: u64,
    community_aware: bool,
    positions: Arc<HashMap<Uuid, egui::Pos2>>,
    cancel: Arc<AtomicBool>,
    receiver: Receiver<DenseEntityOverview>,
}

#[derive(Clone, PartialEq, Eq)]
struct ChartEntityOrderWorkerKey {
    chart_id: Uuid,
    graph_revision: u64,
    sort: EntitySort,
}

struct ChartEntityOrderWorkerResult {
    key: ChartEntityOrderWorkerKey,
    indices: Vec<usize>,
}

struct ChartEntityOrderSnapshot {
    key: ChartEntityOrderWorkerKey,
    next_index: usize,
    entities: Vec<(usize, String, String)>,
}

struct ChartEntityOrderWorker {
    key: ChartEntityOrderWorkerKey,
    cancel: Arc<AtomicBool>,
    receiver: Receiver<ChartEntityOrderWorkerResult>,
}

#[derive(Clone)]
struct CommunityLayoutWorkerResult {
    chart_id: Uuid,
    entity_ids: Vec<Uuid>,
    original_positions: Vec<(f32, f32, bool)>,
    link_endpoints: Vec<(Uuid, Uuid)>,
    positions: Vec<(f32, f32)>,
}

struct CommunityLayoutRestoreSnapshot {
    chart_id: Uuid,
    entities: Vec<(Uuid, f32, f32, bool)>,
}

struct ProximityAnalysisWorkerResult {
    chart_id: Uuid,
    graph_revision: u64,
    origin: Uuid,
    entity_names: HashMap<Uuid, (String, String)>,
    analysis: proximity::Analysis,
}

struct ProximityAnalysisSnapshot {
    chart_id: Uuid,
    graph_revision: u64,
    origin: Uuid,
    entities: Vec<(Uuid, String, String)>,
    links: Vec<(Uuid, Uuid, bool)>,
    next_entity: usize,
    next_link: usize,
}

struct CommunityAnalysisWorkerResult {
    chart_id: Uuid,
    graph_revision: u64,
    analysis: CommunityAnalysis,
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct PathAnalysisCriteria {
    chart_id: Uuid,
    graph_revision: u64,
    start: Uuid,
    goal: Uuid,
    follow_directions: bool,
    time_flow: PathTimeFlow,
    timeline_range: Option<(i64, i64)>,
}

#[derive(Clone)]
struct PathSearchLink {
    from: Uuid,
    to: Uuid,
    directed: bool,
    date: String,
}

struct PathAnalysisWorkerResult {
    criteria: PathAnalysisCriteria,
    path: Option<(Vec<Uuid>, Vec<usize>)>,
}

struct PathAnalysisWorker {
    criteria: PathAnalysisCriteria,
    result: Receiver<PathAnalysisWorkerResult>,
    cancellation: Arc<AtomicBool>,
}

fn proximity_analysis_result_matches(
    active_chart_id: Uuid,
    active_graph_revision: u64,
    selected: Option<Uuid>,
    result: &ProximityAnalysisWorkerResult,
) -> bool {
    result.chart_id == active_chart_id
        && result.graph_revision == active_graph_revision
        && selected == Some(result.origin)
}

fn community_layout_snapshot_matches(
    active_chart_id: Uuid,
    entities: &[Entity],
    links: &[Link],
    result: &CommunityLayoutWorkerResult,
) -> bool {
    active_chart_id == result.chart_id
        && entities.len() == result.entity_ids.len()
        && result.positions.len() == entities.len()
        && entities
            .iter()
            .zip(&result.entity_ids)
            .all(|(entity, id)| entity.id == *id)
        && entities
            .iter()
            .zip(&result.original_positions)
            .all(|(entity, (x, y, pinned))| {
                entity.x == *x && entity.y == *y && entity.position_locked == *pinned
            })
        && links.len() == result.link_endpoints.len()
        && links
            .iter()
            .zip(&result.link_endpoints)
            .all(|(link, (from, to))| link.from == *from && link.to == *to)
}

fn community_layout_restore_matches(
    active_chart_id: Uuid,
    entities: &[Entity],
    snapshot: &CommunityLayoutRestoreSnapshot,
) -> bool {
    active_chart_id == snapshot.chart_id
        && entities.len() == snapshot.entities.len()
        && entities
            .iter()
            .zip(&snapshot.entities)
            .all(|(entity, (id, _, _, pinned))| {
                entity.id == *id && entity.position_locked == *pinned
            })
}

#[derive(Clone)]
struct ConnectionGroup {
    first: Uuid,
    second: Uuid,
    link_indices: Vec<usize>,
}

#[derive(Clone, PartialEq, Eq)]
struct ConnectionTableCacheKey {
    chart_id: Uuid,
    graph_revision: u64,
    view: LinkTableView,
    data_query: String,
    data_source_filter: Option<String>,
    scoped_entity: Option<Uuid>,
    timeline_filter: bool,
    timeline_range: Option<(i64, i64)>,
    pair_filter: Option<(Uuid, Uuid)>,
    sort: LinkSort,
}

#[derive(Clone)]
struct ConnectionTableCache {
    key: ConnectionTableCacheKey,
    indices: std::sync::Arc<Vec<usize>>,
    groups: Option<std::sync::Arc<Vec<ConnectionGroup>>>,
}

struct ConnectionTableWorkerResult {
    key: ConnectionTableCacheKey,
    indices: Vec<usize>,
    groups: Vec<ConnectionGroup>,
}

struct ConnectionTableWorker {
    key: ConnectionTableCacheKey,
    cancel: Arc<AtomicBool>,
    progress: Arc<AtomicUsize>,
    receiver: Receiver<ConnectionTableWorkerResult>,
}

struct ConnectionTableWorkerLink {
    index: usize,
    from: Uuid,
    to: Uuid,
    source_matches: bool,
    date: Option<String>,
    search_text: Option<String>,
    sort_text: String,
    confidence: u8,
}

struct ConnectionTableSnapshot {
    key: ConnectionTableCacheKey,
    entities: Vec<(Uuid, String, String, String)>,
    entity_search_index: HashMap<Uuid, String>,
    links: Vec<ConnectionTableWorkerLink>,
    next_link: usize,
}

const CONNECTION_TABLE_SNAPSHOT_BATCH: usize = 8_192;

#[derive(Clone)]
struct ConnectedEntityCountsCache {
    chart_id: Uuid,
    graph_revision: u64,
    counts: std::sync::Arc<HashMap<Uuid, usize>>,
}

type LinkedEntityPanelRows = Vec<(Uuid, String, String, usize, Vec<(usize, String)>)>;
type SelectedItemLinkedRows = Vec<(Uuid, String, String, Vec<usize>)>;

const LINKED_ENTITY_SCAN_BATCH: usize = 1_024;
const LINKED_ENTITY_SCAN_FRAME_BUDGET: Duration = Duration::from_millis(1);
const LINKED_ENTITY_RECORD_CHUNK_SIZE: usize = 512;

#[derive(Clone, PartialEq, Eq)]
struct LinkedEntityRowsBuildKey {
    chart_id: Uuid,
    graph_revision: u64,
    selected_entity: Uuid,
}

struct LinkedEntityRowsProgress {
    key: LinkedEntityRowsBuildKey,
    next_link: usize,
    links_by_entity: HashMap<Uuid, LinkedEntityRecordChunks>,
    next_entity: usize,
    entity_details: HashMap<Uuid, (String, String)>,
    last_advanced_frame: Option<u64>,
}

struct LinkedEntityRowRecord {
    index: usize,
    date: String,
    label: String,
    connection_id: String,
}

#[derive(Default)]
struct LinkedEntityRecordChunks {
    chunks: Vec<Vec<LinkedEntityRowRecord>>,
    record_count: usize,
}

impl LinkedEntityRecordChunks {
    fn push(&mut self, record: LinkedEntityRowRecord) {
        if self
            .chunks
            .last()
            .is_none_or(|chunk| chunk.len() == LINKED_ENTITY_RECORD_CHUNK_SIZE)
        {
            self.chunks
                .push(Vec::with_capacity(LINKED_ENTITY_RECORD_CHUNK_SIZE));
        }
        self.chunks
            .last_mut()
            .expect("record chunk was initialized")
            .push(record);
        self.record_count += 1;
    }

    fn into_records(self) -> Vec<LinkedEntityRowRecord> {
        let mut records = Vec::with_capacity(self.record_count);
        for mut chunk in self.chunks {
            records.append(&mut chunk);
        }
        records
    }
}

struct LinkedEntityRowsWorkerResult {
    key: LinkedEntityRowsBuildKey,
    panel_rows: LinkedEntityPanelRows,
    selected_rows: SelectedItemLinkedRows,
}

struct LinkedEntityRowsWorker {
    key: LinkedEntityRowsBuildKey,
    cancel: Arc<AtomicBool>,
    receiver: Receiver<LinkedEntityRowsWorkerResult>,
}

#[derive(Clone)]
struct LinkedEntityPanelCache {
    chart_id: Uuid,
    graph_revision: u64,
    selected_entity: Uuid,
    rows: std::sync::Arc<LinkedEntityPanelRows>,
}

#[derive(Clone)]
struct SelectedItemLinkedRecordsCache {
    chart_id: Uuid,
    graph_revision: u64,
    selected_entity: Uuid,
    rows: std::sync::Arc<SelectedItemLinkedRows>,
}

#[derive(Clone)]
struct ProximityEntityNamesCache {
    chart_id: Uuid,
    graph_revision: u64,
    names: std::sync::Arc<HashMap<Uuid, (String, String)>>,
}

#[derive(Clone)]
struct BridgeIncidentRecordsCache {
    chart_id: Uuid,
    graph_revision: u64,
    by_entity: HashMap<Uuid, std::sync::Arc<Vec<usize>>>,
}

#[derive(Clone)]
struct PathPairRecordsCache {
    chart_id: Uuid,
    graph_revision: u64,
    records: std::sync::Arc<HashMap<(Uuid, Uuid), std::sync::Arc<Vec<usize>>>>,
}

#[derive(Clone, Serialize, Deserialize)]
struct ConnectionFact {
    key: String,
    #[serde(default)]
    connection_id: String,
    #[serde(default)]
    source_entity_id: String,
    #[serde(default)]
    target_entity_id: String,
    source: String,
    source_type: String,
    #[serde(default)]
    source_representation: String,
    target: String,
    target_type: String,
    #[serde(default)]
    target_representation: String,
    relationship: String,
    date: String,
    confidence: u8,
    directed: bool,
    source_reference: String,
    notes: String,
    #[serde(default)]
    source_attributes: Vec<(String, String)>,
    #[serde(default)]
    target_attributes: Vec<(String, String)>,
    #[serde(default)]
    attributes: Vec<(String, String)>,
    #[serde(skip)]
    review_fields: Vec<(String, String)>,
}

#[derive(Clone, Serialize, Deserialize)]
struct ConnectionSnapshot {
    #[serde(default = "Uuid::new_v4")]
    id: Uuid,
    #[serde(default)]
    chart_id: Option<Uuid>,
    series: String,
    source_key: String,
    database_path: String,
    #[serde(default)]
    configured_database_path: String,
    query: String,
    #[serde(default)]
    parameters: Vec<(String, String)>,
    captured_at: String,
    #[serde(default)]
    sqlite_schema_version: Option<i64>,
    #[serde(default)]
    sqlite_schema_fingerprint: Option<String>,
    #[serde(default)]
    sqlite_schema_objects: Option<Vec<SqliteSchemaObjectFingerprint>>,
    connections: Vec<ConnectionFact>,
    #[serde(default)]
    skipped_rows: usize,
}

#[derive(Clone, Serialize, Deserialize)]
struct SqliteSchemaObjectFingerprint {
    object_type: String,
    name: String,
    definition_fingerprint: String,
    #[serde(default)]
    rename_fingerprint: String,
    #[serde(default)]
    columns: Vec<SqliteSchemaColumnFingerprint>,
    #[serde(default)]
    columns_available: bool,
}

#[derive(Clone, Serialize, Deserialize)]
struct SqliteSchemaColumnFingerprint {
    name: String,
    #[serde(default)]
    declared_type: String,
    #[serde(default)]
    not_null: bool,
    #[serde(default)]
    primary_key_order: i64,
    #[serde(default)]
    hidden: i64,
}

#[derive(Clone, Serialize, Deserialize)]
struct AutomationJob {
    id: Uuid,
    #[serde(default)]
    chart_id: Option<Uuid>,
    name: String,
    database_path: String,
    series: String,
    query: String,
    #[serde(default)]
    parameters: Vec<(String, String)>,
    #[serde(default = "default_sql_query_timeout_minutes")]
    query_timeout_minutes: u16,
    enabled: bool,
    #[serde(default)]
    minimum_connections: usize,
    #[serde(default)]
    minimum_confidence: Option<u8>,
    #[serde(default)]
    maximum_connections: Option<usize>,
    #[serde(default)]
    maximum_regressions: Option<usize>,
    #[serde(default)]
    maximum_added_connections: Option<usize>,
    #[serde(default)]
    maximum_connection_property_changes: Option<usize>,
    #[serde(default)]
    maximum_entity_property_changes: Option<usize>,
    #[serde(default)]
    maximum_skipped_rows: Option<usize>,
    #[serde(default)]
    require_unchanged_schema: bool,
}

#[derive(Clone, Serialize, Deserialize)]
struct SavedSqlSearch {
    id: Uuid,
    name: String,
    database_path: String,
    series: String,
    query: String,
    #[serde(default)]
    parameters: Vec<(String, String)>,
    /// When set, this parameter is rebound from the current chart selection after loading.
    #[serde(default)]
    seed_parameter_name: Option<String>,
}

#[derive(Clone, Serialize, Deserialize)]
struct SavedSqlSearchPackage {
    format: String,
    schema_version: u32,
    #[serde(default)]
    database_base_path: Option<String>,
    search: SavedSqlSearchPackageDefinition,
}

#[derive(Clone, Serialize, Deserialize)]
struct SavedSqlSearchPackageDefinition {
    name: String,
    database_path: String,
    series: String,
    query: String,
    #[serde(default)]
    parameters: Vec<(String, String)>,
    #[serde(default)]
    seed_parameter_name: Option<String>,
}

#[derive(Clone, Serialize, Deserialize)]
struct AutomationJobPackage {
    format: String,
    schema_version: u32,
    #[serde(default)]
    database_base_path: Option<String>,
    job: AutomationJobPackageDefinition,
}

#[derive(Clone, Serialize, Deserialize)]
struct AutomationJobPackageDefinition {
    name: String,
    #[serde(default)]
    chart_title: Option<String>,
    database_path: String,
    series: String,
    query: String,
    #[serde(default)]
    parameters: Vec<(String, String)>,
    #[serde(default = "default_sql_query_timeout_minutes")]
    query_timeout_minutes: u16,
    #[serde(default)]
    minimum_connections: usize,
    #[serde(default)]
    minimum_confidence: Option<u8>,
    #[serde(default)]
    maximum_connections: Option<usize>,
    #[serde(default)]
    maximum_regressions: Option<usize>,
    #[serde(default)]
    maximum_added_connections: Option<usize>,
    #[serde(default)]
    maximum_connection_property_changes: Option<usize>,
    #[serde(default)]
    maximum_entity_property_changes: Option<usize>,
    #[serde(default)]
    maximum_skipped_rows: Option<usize>,
    #[serde(default)]
    require_unchanged_schema: bool,
}

#[derive(Clone, Serialize, Deserialize)]
struct ImportDesignPackage {
    format: String,
    schema_version: u32,
    design: ImportDesignPackageDefinition,
}

#[derive(Clone, Serialize, Deserialize)]
struct ImportDesignPackageDefinition {
    name: String,
    #[serde(default)]
    mapping: ImportColumnMapping,
    #[serde(default)]
    header_signature: Vec<String>,
}

#[derive(Deserialize)]
struct TranscriptionCandidateManifest {
    schema: String,
    source_file: String,
    source_sha256: String,
    source_bytes: u64,
    page_count: usize,
    normalizer: String,
    trans_head: String,
    ocr_engine: String,
    ocr_render_dpi: u16,
    output_file: String,
    output_sha256: String,
    human_review_required: bool,
    #[serde(default)]
    qwen_analysis_status: String,
    pages: Vec<TranscriptionCandidatePage>,
}

#[derive(Deserialize)]
struct TranscriptionCandidatePage {
    page: usize,
    render_sha256: String,
    normalized_text_sha256: String,
    requires_review: bool,
}

#[derive(Clone, Serialize, Deserialize)]
struct AutomationRun {
    #[serde(default = "Uuid::new_v4")]
    id: Uuid,
    #[serde(default)]
    batch_id: Option<Uuid>,
    #[serde(default)]
    batch_configuration_fingerprint: Option<String>,
    job_id: Uuid,
    #[serde(default)]
    chart_id: Option<Uuid>,
    job_name: String,
    #[serde(default)]
    database_path: String,
    #[serde(default)]
    series: String,
    #[serde(default)]
    query: String,
    #[serde(default)]
    parameters: Vec<(String, String)>,
    #[serde(default = "default_sql_query_timeout_minutes")]
    query_timeout_minutes: u16,
    #[serde(default)]
    parameter_overrides: Option<Vec<(String, String)>>,
    #[serde(default)]
    minimum_connections: usize,
    #[serde(default)]
    minimum_confidence: Option<u8>,
    #[serde(default)]
    maximum_connections: Option<usize>,
    #[serde(default)]
    maximum_regressions: Option<usize>,
    #[serde(default)]
    maximum_added_connections: Option<usize>,
    #[serde(default)]
    maximum_connection_property_changes: Option<usize>,
    #[serde(default)]
    maximum_entity_property_changes: Option<usize>,
    #[serde(default)]
    maximum_skipped_rows: Option<usize>,
    #[serde(default)]
    require_unchanged_schema: bool,
    #[serde(default)]
    enabled: bool,
    #[serde(default)]
    configuration_recorded: bool,
    #[serde(default = "default_automation_run_trigger")]
    trigger: String,
    started_at: String,
    finished_at: String,
    #[serde(default)]
    duration_ms: Option<u64>,
    #[serde(default)]
    sqlite_lock_retries: usize,
    success: bool,
    message: String,
    #[serde(default)]
    schema_diagnosis: Option<SqlSchemaDiagnosis>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    schema_adaptation: Option<SqlSchemaAdaptation>,
    #[serde(default)]
    analyst_note: String,
    #[serde(default)]
    regressions_reviewed: Option<bool>,
    #[serde(default)]
    snapshot_index: Option<usize>,
    #[serde(default)]
    snapshot_id: Option<Uuid>,
    #[serde(default)]
    rerun_of: Option<Uuid>,
}

#[derive(Clone, Serialize, Deserialize)]
struct SqlSchemaDiagnosis {
    baseline_available: bool,
    schema_changed: Option<bool>,
    baseline_fingerprint: Option<String>,
    current_fingerprint: Option<String>,
    query_changed: Option<bool>,
    parameters_changed: Option<bool>,
    summary: String,
}

#[derive(Clone, Serialize, Deserialize)]
struct SqlSchemaAdaptation {
    kind: String,
    #[serde(default)]
    reference: Option<String>,
    #[serde(default)]
    hint: Option<String>,
}

fn automation_run_schema_adaptation_kind(run: &AutomationRun) -> Option<&str> {
    run.schema_adaptation
        .as_ref()
        .map(|adaptation| adaptation.kind.as_str())
        .or_else(|| sql_schema_adaptation_kind(&run.message))
}

fn automation_run_schema_adaptation_reference(run: &AutomationRun) -> Option<String> {
    run.schema_adaptation
        .as_ref()
        .and_then(|adaptation| adaptation.reference.clone())
        .or_else(|| sql_schema_adaptation_reference(&run.message))
}

fn automation_run_schema_adaptation_hint(run: &AutomationRun) -> Option<&str> {
    run.schema_adaptation
        .as_ref()
        .and_then(|adaptation| adaptation.hint.as_deref())
        .or_else(|| sql_schema_adaptation_hint(&run.message))
}

#[derive(Clone, Serialize, Deserialize)]
struct AutomationBatchCheckpoint {
    batch_id: Uuid,
    #[serde(default = "default_automation_batch_trigger")]
    created_trigger: String,
    #[serde(default)]
    has_failed_attempt: Option<bool>,
    configuration_fingerprint: String,
    #[serde(default)]
    selected_jobs: Vec<AutomationBatchJobSelection>,
    #[serde(default)]
    effective_jobs: Vec<AutomationJob>,
    #[serde(default, alias = "successful_jobs")]
    completed_jobs: Vec<AutomationJobCheckpoint>,
}

fn default_automation_batch_trigger() -> String {
    "legacy".into()
}

#[derive(Clone, Serialize, Deserialize)]
struct AutomationBatchJobSelection {
    job_id: Uuid,
    job_name: String,
}

#[derive(Clone, Serialize, Deserialize)]
struct AutomationJobCheckpoint {
    job_id: Uuid,
    run_id: Uuid,
    finished_at: String,
    #[serde(default = "default_checkpoint_success")]
    success: bool,
    #[serde(default)]
    message: String,
    #[serde(default)]
    duration_ms: Option<u64>,
    #[serde(default)]
    sqlite_lock_retries: usize,
    #[serde(default)]
    snapshot_id: Option<Uuid>,
}

fn default_checkpoint_success() -> bool {
    true
}

fn default_automation_run_trigger() -> String {
    "legacy".into()
}

fn automation_run_trigger_label(trigger: &str) -> &str {
    match trigger {
        "desktop" => "Desktop",
        "scheduled" => "Scheduled",
        "cli" => "Command line",
        "replay" => "Replay",
        "legacy" => "Older run",
        other => other,
    }
}

#[derive(Default)]
struct SqlValidationPreview {
    configured_database_path: String,
    series: String,
    query: String,
    parameters: Vec<(String, String)>,
    captured_at: String,
    connection_count: usize,
    skipped_rows: usize,
    has_baseline: bool,
    regression_count: usize,
    added_connection_count: usize,
    connection_property_change_count: usize,
    entity_property_change_count: usize,
    below_minimum_confidence_count: usize,
    change_count: usize,
    changes: Vec<ConnectionDelta>,
    regression_changes: Vec<ConnectionDelta>,
    result_quality: String,
    minimum_connections: usize,
    minimum_confidence: Option<u8>,
    maximum_connections: Option<usize>,
    maximum_regressions: Option<usize>,
    maximum_added_connections: Option<usize>,
    maximum_connection_property_changes: Option<usize>,
    maximum_entity_property_changes: Option<usize>,
    maximum_skipped_rows: Option<usize>,
    connections: Vec<ConnectionFact>,
    selected_connection_keys: HashSet<String>,
    query_result_token: Uuid,
    query_result_source_key: String,
    query_result_database_path: String,
    seeded_query: bool,
    validation_passed: bool,
    page_offset: usize,
    has_more_rows: bool,
    selected_connection_facts: HashMap<String, ConnectionFact>,
    review_filter: String,
    skipped_endpoints: Vec<SkippedSqlEndpoint>,
}

#[derive(Clone)]
struct SkippedSqlEndpoint {
    connection_id: String,
    source: String,
    source_entity_id: String,
    target: String,
    target_entity_id: String,
}

#[derive(Clone)]
struct SqlPlanStep {
    id: i64,
    parent: i64,
    detail: String,
}

struct SqlPlanResult {
    job_id: Option<Uuid>,
    draft: bool,
    job_name: String,
    database_path: String,
    case_path: String,
    query: String,
    parameters: Vec<(String, String)>,
    result: Result<Vec<SqlPlanStep>, String>,
}

struct SqlEntitySourceRows {
    snapshot_id: Uuid,
    source_entity_id: String,
    database_path: String,
    queried_at: String,
    columns: Vec<String>,
    rows: Vec<Vec<String>>,
    rows_scanned: usize,
    scan_limit_reached: bool,
    truncated: bool,
}

struct SqlEntitySourceLookupRequest {
    request_id: Uuid,
    snapshot_id: Uuid,
    chart_entity_id: Uuid,
    case_path: String,
}

struct SqlEntitySourceLookupMessage {
    request: SqlEntitySourceLookupRequest,
    result: Result<SqlEntitySourceRows, String>,
}

#[derive(Default)]
struct SqlPlanSummary {
    scan_steps: usize,
    unindexed_scan_steps: usize,
    indexed_search_steps: usize,
    indexed_scan_steps: usize,
}

fn sql_plan_summary(steps: &[SqlPlanStep]) -> SqlPlanSummary {
    let mut summary = SqlPlanSummary::default();
    for step in steps {
        let detail = step.detail.to_ascii_uppercase();
        let is_scan = detail.contains("SCAN ");
        let uses_index = detail.contains("USING INDEX")
            || detail.contains("USING COVERING INDEX")
            || detail.contains("AUTOMATIC INDEX")
            || detail.contains("AUTOMATIC COVERING INDEX")
            || detail.contains("USING INTEGER PRIMARY KEY")
            || detail.contains("USING PRIMARY KEY");
        if is_scan {
            summary.scan_steps += 1;
            if uses_index {
                summary.indexed_scan_steps += 1;
            } else if !detail.contains("VIRTUAL TABLE INDEX") && !detail.contains("CONSTANT ROW") {
                summary.unindexed_scan_steps += 1;
            }
        } else if detail.starts_with("SEARCH ") && uses_index {
            summary.indexed_search_steps += 1;
        }
    }
    summary
}

fn sql_plan_step_depths(steps: &[SqlPlanStep]) -> Vec<usize> {
    let parents: HashMap<i64, i64> = steps.iter().map(|step| (step.id, step.parent)).collect();
    steps
        .iter()
        .map(|step| {
            let mut depth = 0;
            let mut current = step.id;
            let mut seen = HashSet::new();
            seen.insert(current);
            while let Some(parent) = parents.get(&current).copied() {
                if parent == current || !seen.insert(parent) {
                    break;
                }
                depth += 1;
                current = parent;
            }
            depth
        })
        .collect()
}

#[derive(Clone)]
struct SqlQueryTemplate {
    object_name: String,
    query: String,
    endpoint_identity_count: usize,
    has_stable_connection_id: bool,
    endpoint_join_count: usize,
    recognized_field_count: usize,
}
type SqlSchemaTemplates = Vec<SqlQueryTemplate>;
struct SqliteSchemaInventory {
    objects: Vec<serde_json::Value>,
    schema_version: i64,
    schema_fingerprint: String,
    schema_object_fingerprints: Vec<SqliteSchemaObjectFingerprint>,
}
type SqlSchemaInspection = Result<(SqlSchemaTemplates, Vec<String>, SqliteSchemaInventory), String>;

struct AutomationParameterOverrides {
    global: Vec<(String, String)>,
    scoped: Vec<(String, String, String)>,
}

#[derive(Clone, Serialize, Deserialize)]
struct CaseFile {
    #[serde(default)]
    format_version: u32,
    title: String,
    #[serde(default)]
    description: String,
    entities: Vec<Entity>,
    links: Vec<Link>,
    #[serde(default)]
    labels: Vec<ChartLabel>,
    #[serde(default = "Uuid::new_v4")]
    active_chart_id: Uuid,
    #[serde(default = "default_chart_title")]
    active_chart_title: String,
    #[serde(default = "default_chart_zoom")]
    active_chart_zoom: f32,
    #[serde(default)]
    active_chart_pan: [f32; 2],
    #[serde(default, skip_serializing_if = "Option::is_none")]
    chart_coordinate_bounds: Option<[f32; 4]>,
    #[serde(default)]
    chart_tabs: Vec<ChartDocument>,
    #[serde(default)]
    chart_templates: Vec<ChartTemplate>,
    #[serde(default)]
    active_chart_template: Option<Uuid>,
    #[serde(default)]
    snapshots: Vec<ConnectionSnapshot>,
    #[serde(default)]
    automation_jobs: Vec<AutomationJob>,
    #[serde(default)]
    automation_runs: Vec<AutomationRun>,
    #[serde(default)]
    automation_batches: Vec<AutomationBatchCheckpoint>,
    #[serde(default)]
    import_specifications: Vec<ImportSpecification>,
    #[serde(default)]
    graphml_source_catalogs: Vec<serde_json::Value>,
    #[serde(default)]
    saved_paths: Vec<SavedPath>,
    #[serde(default)]
    selection_sets: Vec<SavedSelectionSet>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    saved_sql_searches: Vec<SavedSqlSearch>,
}

struct CaseFingerprintWriter([std::collections::hash_map::DefaultHasher; 2]);

impl Write for CaseFingerprintWriter {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.0[0].write(bytes);
        self.0[1].write(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

fn case_fingerprint(case: &CaseFile) -> Result<[u64; 2], serde_json::Error> {
    let mut second = std::collections::hash_map::DefaultHasher::new();
    second.write_u8(0xA7);
    let mut writer =
        CaseFingerprintWriter([std::collections::hash_map::DefaultHasher::new(), second]);
    serde_json::to_writer(&mut writer, case)?;
    Ok([writer.0[0].finish(), writer.0[1].finish()])
}

#[cfg(test)]
#[test]
fn case_fingerprint_matches_compact_json_without_buffering_the_document() {
    let mut case: CaseFile =
        serde_json::from_str(include_str!("../fixtures/chart/correctness.case.json"))
            .expect("correctness fixture is valid");
    let json = serde_json::to_string(&case).expect("fixture serializes");
    let round_trip: CaseFile = serde_json::from_str(&json).expect("compact JSON round-trips");
    assert_eq!(
        case_fingerprint(&case).unwrap(),
        case_fingerprint(&round_trip).unwrap()
    );

    let mut app = App::automation_context(round_trip, "/tmp/case-fingerprint-check.case.json");
    let original_zoom = app.chart_zoom;
    assert!(!app.has_unsaved_changes());
    app.chart_zoom = clamp_chart_zoom(original_zoom * 1.2);
    assert!(
        app.has_unsaved_changes_hint(),
        "viewport edits set the fast dirty hint"
    );
    assert!(app.has_unsaved_changes(), "viewport edits remain dirty");
    app.chart_zoom = original_zoom;
    assert!(
        app.has_unsaved_changes_hint(),
        "the hint remains conservative until an exact check confirms the saved state"
    );
    assert!(
        !app.has_unsaved_changes(),
        "restoring the saved viewport clears dirty state"
    );
    assert!(!app.has_unsaved_changes_hint());

    let before_edit = case_fingerprint(&case).unwrap();
    case.description.push_str(" Â· changed");
    assert_ne!(case_fingerprint(&case).unwrap(), before_edit);
}

#[derive(Clone, Serialize, Deserialize)]
struct ChartDocument {
    id: Uuid,
    title: String,
    #[serde(default = "default_chart_zoom")]
    zoom: f32,
    #[serde(default)]
    pan: [f32; 2],
    #[serde(default, skip_serializing_if = "Option::is_none")]
    coordinate_bounds: Option<[f32; 4]>,
    entities: Vec<Entity>,
    links: Vec<Link>,
    #[serde(default)]
    labels: Vec<ChartLabel>,
    #[serde(default)]
    template_id: Option<Uuid>,
}

#[derive(Clone, Serialize, Deserialize)]
struct ChartTemplate {
    id: Uuid,
    name: String,
    entity_styles: Vec<ChartTemplateEntityStyle>,
    relationship_types: Vec<String>,
    #[serde(default)]
    conditional_rules: Vec<ChartLegendEntry>,
    #[serde(default)]
    conditional_rules_truncated: bool,
}

#[derive(Clone, Serialize, Deserialize)]
struct ChartTemplateEntityStyle {
    kind: String,
    representation: EntityRepresentation,
    color: [u8; 3],
}

#[derive(Clone, Serialize, Deserialize)]
struct ChartLabel {
    id: Uuid,
    text: String,
    x: f32,
    y: f32,
    #[serde(default = "default_chart_label_font_size")]
    font_size: f32,
    #[serde(default = "default_chart_label_color")]
    color: [u8; 3],
    #[serde(default)]
    is_legend: bool,
    #[serde(default)]
    legend_entries: Vec<ChartLegendEntry>,
    #[serde(default)]
    legend_entries_truncated: bool,
    #[serde(default)]
    template_rules_for: Option<Uuid>,
}

const MAX_CHART_LEGEND_ENTRIES: usize = 24;
const MAX_CHART_LEGEND_DESCRIPTION_BYTES: usize = 4_096;
const MAX_CHART_LEGEND_CONDITIONS: usize = 8;
const MAX_CHART_LEGEND_CONDITION_DEPTH: usize = 4;
const MAX_CHART_TEMPLATE_CONDITIONAL_RULES: usize = MAX_CHART_LEGEND_ENTRIES * 4;
const PROXIMITY_MAP_SELECTED_EDGE_COLOR: egui::Color32 = egui::Color32::from_rgb(244, 224, 166);
const PROXIMITY_MAP_SELECTED_NODE_COLOR: egui::Color32 = egui::Color32::from_rgb(244, 224, 166);
const PROXIMITY_MAP_DIRECTION_COLOR: egui::Color32 = egui::Color32::from_rgb(84, 194, 205);
const PROXIMITY_MAP_HOVER_EDGE_COLOR: egui::Color32 = egui::Color32::from_rgb(118, 221, 231);
const PROXIMITY_MAP_ROUTE_SEGMENTS: usize = 12;

fn proximity_map_node_radius(member_count: usize) -> f32 {
    (15.0 + (member_count as f32).max(1.0).log2() * 2.0).clamp(15.0, 23.0)
}

fn proximity_map_node_hit_radius(member_count: usize, is_proxy: bool) -> f32 {
    proximity_map_node_radius(member_count) + if is_proxy { 7.0 } else { 4.0 }
}

fn proximity_group_sample_names(
    group: &proximity::ContactGroup,
    entity_names: &HashMap<Uuid, (String, String)>,
) -> String {
    let names = group
        .members
        .iter()
        .take(2)
        .filter_map(|id| entity_names.get(id).map(|(name, _)| name.as_str()))
        .collect::<Vec<_>>();
    let remaining = group.members.len().saturating_sub(names.len());
    if remaining == 0 {
        names.join(" Â· ")
    } else if names.is_empty() {
        format!("+{remaining} entities")
    } else {
        format!("{} Â· +{remaining}", names.join(" Â· "))
    }
}

fn proximity_map_node_position(column: usize, row: usize) -> egui::Pos2 {
    egui::pos2(74.0 + column as f32 * 148.0, 50.0 + row as f32 * 64.0)
}

fn proximity_map_edge_route(
    first: egui::Pos2,
    second: egui::Pos2,
    interaction_index: usize,
) -> [egui::Pos2; PROXIMITY_MAP_ROUTE_SEGMENTS + 1] {
    let control = proximity_map_edge_control_point(first, second, interaction_index);
    std::array::from_fn(|step| {
        let t = step as f32 / PROXIMITY_MAP_ROUTE_SEGMENTS as f32;
        let inverse = 1.0 - t;
        let point = first.to_vec2() * (inverse * inverse)
            + control.to_vec2() * (2.0 * inverse * t)
            + second.to_vec2() * (t * t);
        egui::pos2(point.x, point.y)
    })
}

fn proximity_map_edge_control_point(
    first: egui::Pos2,
    second: egui::Pos2,
    interaction_index: usize,
) -> egui::Pos2 {
    let delta = second - first;
    let length = delta.length();
    let normal = if length > f32::EPSILON {
        egui::vec2(-delta.y / length, delta.x / length)
    } else {
        egui::Vec2::ZERO
    };
    let lane = (interaction_index % 9) as f32 - 4.0;
    first + delta * 0.5 + normal * lane * 5.0
}

fn proximity_map_route_length(route: &[egui::Pos2]) -> f32 {
    route
        .windows(2)
        .map(|segment| segment[0].distance(segment[1]))
        .sum()
}

fn proximity_map_edge_may_intersect_viewport(
    first: egui::Pos2,
    second: egui::Pos2,
    interaction_index: usize,
    viewport: egui::Rect,
) -> bool {
    let control = proximity_map_edge_control_point(first, second, interaction_index);
    if !first.x.is_finite()
        || !first.y.is_finite()
        || !second.x.is_finite()
        || !second.y.is_finite()
        || !control.x.is_finite()
        || !control.y.is_finite()
    {
        return true;
    }
    // A quadratic BÃ©zier stays within the convex hull of its endpoints and
    // control point, so this coarse test is conservative before route sampling.
    let minimum = egui::pos2(
        first.x.min(second.x).min(control.x),
        first.y.min(second.y).min(control.y),
    );
    let maximum = egui::pos2(
        first.x.max(second.x).max(control.x),
        first.y.max(second.y).max(control.y),
    );
    // Keep route strokes, arrows and the 8-point picking tolerance available
    // when their centerline sits just beyond the scroll viewport edge.
    egui::Rect::from_min_max(minimum, maximum)
        .expand(10.0)
        .intersects(viewport)
}

fn proximity_map_route_point_with_offset(
    route: &[egui::Pos2],
    distance: f32,
    offset: f32,
) -> egui::Pos2 {
    let mut remaining = distance.max(0.0);
    for segment in route.windows(2) {
        let length = segment[0].distance(segment[1]);
        if remaining <= length {
            let t = if length > f32::EPSILON {
                remaining / length
            } else {
                0.0
            };
            let direction = (segment[1] - segment[0]).normalized();
            let normal = egui::vec2(-direction.y, direction.x);
            return segment[0].lerp(segment[1], t) + normal * offset;
        }
        remaining -= length;
    }
    route.last().copied().unwrap_or(egui::Pos2::ZERO)
}

fn proximity_map_route_tangent(route: &[egui::Pos2], distance: f32) -> egui::Vec2 {
    let mut remaining = distance.max(0.0);
    for segment in route.windows(2) {
        let delta = segment[1] - segment[0];
        let length = delta.length();
        if remaining <= length && length > f32::EPSILON {
            return delta / length;
        }
        remaining -= length;
    }
    route
        .windows(2)
        .rev()
        .find_map(|segment| {
            let delta = segment[1] - segment[0];
            (delta.length_sq() > f32::EPSILON).then(|| delta.normalized())
        })
        .unwrap_or(egui::Vec2::ZERO)
}

fn proximity_map_paint_direction_markers(
    painter: &egui::Painter,
    route: &[egui::Pos2],
    forward_count: usize,
    reverse_count: usize,
) {
    let route_length = proximity_map_route_length(route);
    if route_length <= f32::EPSILON {
        return;
    }

    let reciprocal = forward_count > 0 && reverse_count > 0;
    let lane = if reciprocal { 2.0 } else { 0.0 };
    let midpoint = route_length * 0.5;
    let arrow_half_length = (route_length * 0.08).clamp(4.0, 6.0);
    let arrow_center = proximity_map_route_point_with_offset(route, midpoint, lane);
    let tangent = proximity_map_route_tangent(route, midpoint);
    let stroke = egui::Stroke::new(1.2_f32, PROXIMITY_MAP_DIRECTION_COLOR);

    if forward_count > 0 {
        let start = arrow_center - tangent * arrow_half_length;
        let end = arrow_center + tangent * arrow_half_length;
        painter.arrow(start, end - start, stroke);
    }
    if reverse_count > 0 {
        let reverse_center = proximity_map_route_point_with_offset(route, midpoint, -lane);
        let reverse_tangent = -tangent;
        let reverse_start = reverse_center - reverse_tangent * arrow_half_length;
        let reverse_end = reverse_center + reverse_tangent * arrow_half_length;
        painter.arrow(reverse_start, reverse_end - reverse_start, stroke);
    }
}

fn proximity_map_distance_to_segment(
    point: egui::Pos2,
    first: egui::Pos2,
    second: egui::Pos2,
) -> f32 {
    let segment = second - first;
    let length_sq = segment.length_sq();
    if length_sq <= f32::EPSILON {
        return point.distance(first);
    }
    let t = ((point - first).dot(segment) / length_sq).clamp(0.0, 1.0);
    point.distance(first + segment * t)
}

fn proximity_map_height(row_count: usize) -> f32 {
    50.0 + row_count as f32 * 64.0
}

fn proximity_hop_summary_ui(
    ui: &mut egui::Ui,
    analysis_origin: Uuid,
    hop_summaries: &[proximity::HopGroupSummary],
) {
    egui::ScrollArea::vertical()
        .id_salt(("proximity_hop_group_overview", analysis_origin))
        .max_height(190.0)
        .show_rows(ui, 20.0, hop_summaries.len(), |ui, visible_hops| {
            egui::Grid::new(("proximity_hop_group_grid", analysis_origin))
                .striped(true)
                .show(ui, |ui| {
                    for hop in visible_hops {
                        let summary = hop_summaries[hop];
                        ui.label(format!("Hop {hop}"));
                        ui.label(count_with_noun(summary.group_count, "group", "groups"));
                        ui.label(count_with_noun(
                            summary.contact_count,
                            "group contact",
                            "group contacts",
                        ));
                        ui.label(count_with_noun(summary.entity_count, "entity", "entities"));
                        ui.end_row();
                    }
                });
        });
}

fn count_with_noun(count: usize, singular: &str, plural: &str) -> String {
    format!("{count} {}", if count == 1 { singular } else { plural })
}

fn chart_template_saved_status(
    action: &str,
    name: &str,
    conditional_rule_count: usize,
    conditional_rules_truncated: bool,
) -> String {
    let mut status = format!("CHART TEMPLATE {action} Â· {name}");
    if conditional_rule_count > 0 {
        status.push_str(&format!(" Â· {conditional_rule_count} CONDITIONAL RULES"));
    }
    if conditional_rules_truncated {
        status.push_str(" Â· RULE LIMIT REACHED");
    }
    status
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
struct ChartLegendEntry {
    description: String,
    #[serde(default)]
    symbol: ChartLegendSymbol,
    #[serde(default = "default_chart_legend_entry_color")]
    color: [u8; 3],
    #[serde(default)]
    attribute_class: Option<String>,
    #[serde(default)]
    show_on_chart: bool,
    #[serde(default)]
    conditional_color: bool,
    #[serde(default)]
    match_exact_value: bool,
    #[serde(default)]
    condition: ChartLegendCondition,
    #[serde(default)]
    conditional_value: String,
    #[serde(default)]
    additional_conditions: Vec<ChartLegendConditionRule>,
    #[serde(default)]
    additional_conditions_match_any: bool,
    #[serde(default)]
    condition_expression: Option<ChartLegendConditionExpression>,
    #[serde(default)]
    conditional_line_width: Option<f32>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
struct ChartLegendConditionRule {
    #[serde(default)]
    attribute_class: String,
    #[serde(default)]
    condition: ChartLegendCondition,
    #[serde(default)]
    value: String,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
enum ChartLegendConditionExpression {
    Condition(ChartLegendConditionRule),
    All(Vec<ChartLegendConditionExpression>),
    Any(Vec<ChartLegendConditionExpression>),
}

#[derive(Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum ChartLegendCondition {
    #[default]
    AnyValue,
    IsSet,
    IsAbsent,
    Equal,
    NotEqual,
    GreaterThan,
    GreaterThanOrEqual,
    LessThan,
    LessThanOrEqual,
    BeforeDate,
    OnOrBeforeDate,
    AfterDate,
    OnOrAfterDate,
    Contains,
    DoesNotContain,
    StartsWith,
    EndsWith,
}

impl ChartLegendCondition {
    const fn options() -> &'static [Self] {
        &[
            Self::AnyValue,
            Self::IsSet,
            Self::IsAbsent,
            Self::Equal,
            Self::NotEqual,
            Self::GreaterThan,
            Self::GreaterThanOrEqual,
            Self::LessThan,
            Self::LessThanOrEqual,
            Self::BeforeDate,
            Self::OnOrBeforeDate,
            Self::AfterDate,
            Self::OnOrAfterDate,
            Self::Contains,
            Self::DoesNotContain,
            Self::StartsWith,
            Self::EndsWith,
        ]
    }

    fn label(self) -> &'static str {
        match self {
            Self::AnyValue => "Any value",
            Self::IsSet => "Is set",
            Self::IsAbsent => "Is absent",
            Self::Equal => "Equal to",
            Self::NotEqual => "Not equal to",
            Self::GreaterThan => "Greater than",
            Self::GreaterThanOrEqual => "At least",
            Self::LessThan => "Less than",
            Self::LessThanOrEqual => "At most",
            Self::BeforeDate => "Before date",
            Self::OnOrBeforeDate => "On or before date",
            Self::AfterDate => "After date",
            Self::OnOrAfterDate => "On or after date",
            Self::Contains => "Contains",
            Self::DoesNotContain => "Does not contain",
            Self::StartsWith => "Starts with",
            Self::EndsWith => "Ends with",
        }
    }
}

#[derive(Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum ChartLegendSymbol {
    #[default]
    Marker,
    Entity,
    Relationship,
    AttributeCircle,
    AttributeSquare,
    AttributeTriangle,
    AttributeDiamond,
}

impl ChartLegendSymbol {
    fn is_attribute(self) -> bool {
        matches!(
            self,
            Self::AttributeCircle
                | Self::AttributeSquare
                | Self::AttributeTriangle
                | Self::AttributeDiamond
        )
    }

    fn label(self) -> &'static str {
        match self {
            Self::Marker => "Marker",
            Self::Entity => "Entity",
            Self::Relationship => "Link",
            Self::AttributeCircle => "Attribute Â· circle",
            Self::AttributeSquare => "Attribute Â· square",
            Self::AttributeTriangle => "Attribute Â· triangle",
            Self::AttributeDiamond => "Attribute Â· diamond",
        }
    }
}

fn paint_attribute_symbol(
    painter: &egui::Painter,
    center: egui::Pos2,
    zoom: f32,
    symbol: ChartLegendSymbol,
    color: egui::Color32,
) {
    let radius = 4.0 * zoom.clamp(0.55, 3.0);
    match symbol {
        ChartLegendSymbol::AttributeCircle => {
            painter.circle_filled(center, radius, color);
        }
        ChartLegendSymbol::AttributeSquare => {
            painter.rect_filled(
                egui::Rect::from_center_size(center, egui::vec2(radius * 2.0, radius * 2.0)),
                1.0,
                color,
            );
        }
        ChartLegendSymbol::AttributeTriangle => {
            painter.add(egui::Shape::convex_polygon(
                vec![
                    center + egui::vec2(0.0, -radius),
                    center + egui::vec2(radius, radius),
                    center + egui::vec2(-radius, radius),
                ],
                color,
                egui::Stroke::NONE,
            ));
        }
        ChartLegendSymbol::AttributeDiamond => {
            painter.add(egui::Shape::convex_polygon(
                vec![
                    center + egui::vec2(0.0, -radius),
                    center + egui::vec2(radius, 0.0),
                    center + egui::vec2(0.0, radius),
                    center + egui::vec2(-radius, 0.0),
                ],
                color,
                egui::Stroke::NONE,
            ));
        }
        _ => {}
    }
}

fn default_chart_legend_entry_color() -> [u8; 3] {
    [73, 211, 207]
}

fn default_chart_label_font_size() -> f32 {
    13.0
}

fn default_chart_label_color() -> [u8; 3] {
    [225, 232, 237]
}

fn default_chart_zoom() -> f32 {
    1.0
}

fn chart_view_needs_initial_fit(case: &CaseFile) -> bool {
    case.chart_coordinate_bounds.is_none()
        && case.active_chart_zoom == default_chart_zoom()
        && case.active_chart_pan == [0.0, 0.0]
}

fn clamp_chart_zoom(zoom: f32) -> f32 {
    if zoom.is_finite() {
        zoom.clamp(0.25, 3.0)
    } else {
        default_chart_zoom()
    }
}

fn chart_pan_from_saved(pan: [f32; 2]) -> egui::Vec2 {
    egui::Vec2::new(
        if pan[0].is_finite() { pan[0] } else { 0.0 },
        if pan[1].is_finite() { pan[1] } else { 0.0 },
    )
}

fn chart_label_bounds(text: &str, center: egui::Pos2, zoom: f32, font_size: f32) -> egui::Rect {
    let font_size = font_size.clamp(8.0, 48.0);
    let lines = text.lines().collect::<Vec<_>>();
    let width = lines
        .iter()
        .map(|line| line.chars().count())
        .max()
        .unwrap_or(1)
        .max(1) as f32
        * font_size
        * 0.62
        * zoom;
    let height = lines.len().max(1) as f32 * font_size * 1.35 * zoom;
    egui::Rect::from_center_size(
        center,
        egui::vec2(width + 20.0 * zoom, height + 12.0 * zoom),
    )
}

fn chart_canvas_item_bounds(label: &ChartLabel, center: egui::Pos2, zoom: f32) -> egui::Rect {
    if !label.is_legend {
        return chart_label_bounds(&label.text, center, zoom, label.font_size);
    }
    let font_size = label.font_size.clamp(8.0, 16.0);
    let description_width = label
        .legend_entries
        .iter()
        .map(|entry| entry.description.chars().count())
        .max()
        .unwrap_or(12)
        .max(label.text.chars().count())
        .max(12) as f32
        * font_size
        * 0.58;
    let minimum_width = if label.legend_entries_truncated {
        260.0
    } else {
        128.0
    };
    let width = (description_width + 44.0).clamp(minimum_width, 860.0) * zoom;
    let footer_rows = if label.legend_entries_truncated {
        1.0
    } else {
        0.0
    };
    let height =
        (font_size * 1.5 * (label.legend_entries.len() as f32 + 1.0 + footer_rows) + 20.0) * zoom;
    egui::Rect::from_center_size(center, egui::vec2(width, height))
}

fn chart_legend_entries(case: &CaseFile) -> (Vec<ChartLegendEntry>, bool) {
    let mut entries = Vec::new();
    let mut seen_entity_types = HashSet::new();
    let mut seen_relationship_types = HashSet::new();
    let mut seen_attribute_classes = HashSet::new();
    let mut truncated = false;
    for entity in &case.entities {
        let description = entity.kind.trim();
        if !description.is_empty() && seen_entity_types.insert(description.to_ascii_lowercase()) {
            if entries.len() >= MAX_CHART_LEGEND_ENTRIES {
                truncated = true;
                continue;
            }
            entries.push(ChartLegendEntry {
                description: truncate_chart_label(description, 1_024),
                symbol: ChartLegendSymbol::Entity,
                color: entity.color,
                attribute_class: None,
                show_on_chart: false,
                conditional_color: false,
                match_exact_value: false,
                condition: ChartLegendCondition::AnyValue,
                conditional_value: String::new(),
                additional_conditions: Vec::new(),
                additional_conditions_match_any: false,
                condition_expression: None,
                conditional_line_width: None,
            });
        }
    }
    for link in &case.links {
        let description = link.label.trim();
        if !description.is_empty()
            && seen_relationship_types.insert(description.to_ascii_lowercase())
        {
            if entries.len() >= MAX_CHART_LEGEND_ENTRIES {
                truncated = true;
                continue;
            }
            entries.push(ChartLegendEntry {
                description: truncate_chart_label(description, 1_024),
                symbol: ChartLegendSymbol::Relationship,
                color: default_chart_legend_entry_color(),
                attribute_class: None,
                show_on_chart: false,
                conditional_color: false,
                match_exact_value: false,
                condition: ChartLegendCondition::AnyValue,
                conditional_value: String::new(),
                additional_conditions: Vec::new(),
                additional_conditions_match_any: false,
                condition_expression: None,
                conditional_line_width: None,
            });
        }
    }
    for entity in &case.entities {
        for (attribute_name, _) in &entity.attributes {
            let attribute_name = attribute_name.trim();
            if attribute_name.is_empty()
                || !seen_attribute_classes.insert(attribute_name.to_ascii_lowercase())
            {
                continue;
            }
            if attribute_name.len() > MAX_CHART_LEGEND_DESCRIPTION_BYTES {
                truncated = true;
                continue;
            }
            if entries.len() >= MAX_CHART_LEGEND_ENTRIES {
                truncated = true;
                continue;
            }
            entries.push(ChartLegendEntry {
                description: truncate_chart_label(attribute_name, 1_024),
                symbol: ChartLegendSymbol::AttributeCircle,
                color: default_chart_legend_entry_color(),
                attribute_class: Some(attribute_name.to_owned()),
                show_on_chart: false,
                conditional_color: false,
                match_exact_value: false,
                condition: ChartLegendCondition::AnyValue,
                conditional_value: String::new(),
                additional_conditions: Vec::new(),
                additional_conditions_match_any: false,
                condition_expression: None,
                conditional_line_width: None,
            });
        }
    }
    for link in &case.links {
        for (attribute_name, _) in &link.attributes {
            let attribute_name = attribute_name.trim();
            if attribute_name.is_empty()
                || !seen_attribute_classes.insert(attribute_name.to_ascii_lowercase())
            {
                continue;
            }
            if attribute_name.len() > MAX_CHART_LEGEND_DESCRIPTION_BYTES
                || entries.len() >= MAX_CHART_LEGEND_ENTRIES
            {
                truncated = true;
                continue;
            }
            entries.push(ChartLegendEntry {
                description: truncate_chart_label(attribute_name, 1_024),
                symbol: ChartLegendSymbol::AttributeCircle,
                color: default_chart_legend_entry_color(),
                attribute_class: Some(attribute_name.to_owned()),
                show_on_chart: false,
                conditional_color: false,
                match_exact_value: false,
                condition: ChartLegendCondition::AnyValue,
                conditional_value: String::new(),
                additional_conditions: Vec::new(),
                additional_conditions_match_any: false,
                condition_expression: None,
                conditional_line_width: None,
            });
        }
    }
    (entries, truncated)
}

fn chart_conditional_attribute_color(
    attributes: &[(String, String)],
    labels: &[ChartLabel],
) -> Option<[u8; 3]> {
    chart_matching_conditional_entry(attributes, labels).map(|entry| entry.color)
}

fn chart_conditional_attribute_line_width(
    attributes: &[(String, String)],
    labels: &[ChartLabel],
) -> Option<f32> {
    chart_matching_conditional_entry(attributes, labels)
        .and_then(|entry| entry.conditional_line_width)
}

fn chart_matching_conditional_entry<'a>(
    attributes: &[(String, String)],
    labels: &'a [ChartLabel],
) -> Option<&'a ChartLegendEntry> {
    let template_entries = labels
        .iter()
        .filter(|label| label.is_legend && label.template_rules_for.is_some())
        .flat_map(|label| &label.legend_entries);
    let chart_entries = labels
        .iter()
        .filter(|label| label.is_legend && label.template_rules_for.is_none())
        .flat_map(|label| &label.legend_entries);
    for entry in template_entries.chain(chart_entries) {
        if !entry.conditional_color || !entry.symbol.is_attribute() {
            continue;
        }
        let matches = if let Some(expression) = entry.condition_expression.as_ref() {
            chart_legend_condition_expression_matches(expression, attributes, 0)
        } else {
            let Some(attribute_class) = entry
                .attribute_class
                .as_deref()
                .map(str::trim)
                .filter(|name| !name.is_empty())
            else {
                continue;
            };
            let value = attributes
                .iter()
                .find(|(name, _)| name.trim().eq_ignore_ascii_case(attribute_class))
                .map(|(_, value)| value.as_str());
            let primary_matches = if entry.match_exact_value {
                value.is_some_and(|value| value.eq_ignore_ascii_case(&entry.conditional_value))
            } else {
                chart_legend_condition_matches(entry.condition, value, &entry.conditional_value)
            };
            let additional_match = if entry.additional_conditions.is_empty() {
                true
            } else if entry.additional_conditions_match_any {
                entry
                    .additional_conditions
                    .iter()
                    .any(|rule| chart_legend_additional_condition_matches(attributes, rule))
            } else {
                entry
                    .additional_conditions
                    .iter()
                    .all(|rule| chart_legend_additional_condition_matches(attributes, rule))
            };
            primary_matches && additional_match
        };
        if matches {
            return Some(entry);
        }
    }
    None
}

fn chart_legend_additional_condition_matches(
    attributes: &[(String, String)],
    rule: &ChartLegendConditionRule,
) -> bool {
    if rule.attribute_class.trim().is_empty() {
        return false;
    }
    let value = attributes
        .iter()
        .find(|(name, _)| {
            name.trim()
                .eq_ignore_ascii_case(rule.attribute_class.trim())
        })
        .map(|(_, value)| value.as_str());
    chart_legend_condition_matches(rule.condition, value, &rule.value)
}

fn chart_legend_condition_expression_matches(
    expression: &ChartLegendConditionExpression,
    attributes: &[(String, String)],
    depth: usize,
) -> bool {
    if depth > MAX_CHART_LEGEND_CONDITION_DEPTH {
        return false;
    }
    match expression {
        ChartLegendConditionExpression::Condition(rule) => {
            chart_legend_additional_condition_matches(attributes, rule)
        }
        ChartLegendConditionExpression::All(children) => {
            depth < MAX_CHART_LEGEND_CONDITION_DEPTH
                && !children.is_empty()
                && children.iter().all(|child| {
                    chart_legend_condition_expression_matches(child, attributes, depth + 1)
                })
        }
        ChartLegendConditionExpression::Any(children) => {
            depth < MAX_CHART_LEGEND_CONDITION_DEPTH
                && !children.is_empty()
                && children.iter().any(|child| {
                    chart_legend_condition_expression_matches(child, attributes, depth + 1)
                })
        }
    }
}

fn chart_legend_condition_expression_leaf_count(
    expression: &ChartLegendConditionExpression,
) -> usize {
    match expression {
        ChartLegendConditionExpression::Condition(_) => 1,
        ChartLegendConditionExpression::All(children)
        | ChartLegendConditionExpression::Any(children) => children
            .iter()
            .map(chart_legend_condition_expression_leaf_count)
            .sum(),
    }
}

fn chart_legend_condition_expression_is_valid(
    expression: &ChartLegendConditionExpression,
    depth: usize,
) -> bool {
    if depth > MAX_CHART_LEGEND_CONDITION_DEPTH {
        return false;
    }
    match expression {
        ChartLegendConditionExpression::Condition(rule) => {
            !rule.attribute_class.trim().is_empty()
                && rule.attribute_class.len() <= MAX_CHART_LEGEND_DESCRIPTION_BYTES
                && rule.value.len() <= MAX_CHART_LEGEND_DESCRIPTION_BYTES
        }
        ChartLegendConditionExpression::All(children)
        | ChartLegendConditionExpression::Any(children) => {
            depth < MAX_CHART_LEGEND_CONDITION_DEPTH
                && !children.is_empty()
                && children
                    .iter()
                    .all(|child| chart_legend_condition_expression_is_valid(child, depth + 1))
        }
    }
}

fn chart_legend_condition_expression_from_entry(
    entry: &ChartLegendEntry,
) -> ChartLegendConditionExpression {
    let primary = ChartLegendConditionExpression::Condition(ChartLegendConditionRule {
        attribute_class: entry.attribute_class.clone().unwrap_or_default(),
        condition: if entry.match_exact_value {
            ChartLegendCondition::Equal
        } else {
            entry.condition
        },
        value: entry.conditional_value.clone(),
    });
    let mut conditions = vec![primary];
    if !entry.additional_conditions.is_empty() {
        let additional = entry
            .additional_conditions
            .iter()
            .cloned()
            .map(ChartLegendConditionExpression::Condition)
            .collect();
        conditions.push(if entry.additional_conditions_match_any {
            ChartLegendConditionExpression::Any(additional)
        } else {
            ChartLegendConditionExpression::All(additional)
        });
    }
    ChartLegendConditionExpression::All(conditions)
}

fn chart_legend_condition_rule_editor(
    ui: &mut egui::Ui,
    rule: &mut ChartLegendConditionRule,
    id: egui::Id,
    width: f32,
) {
    ui.add(
        egui::TextEdit::singleline(&mut rule.attribute_class)
            .hint_text("Attribute class")
            .char_limit(MAX_CHART_LEGEND_DESCRIPTION_BYTES)
            .desired_width((width * 0.3).clamp(80.0, 130.0)),
    );
    egui::ComboBox::from_id_salt(id)
        .selected_text(rule.condition.label())
        .show_ui(ui, |ui| {
            for option in ChartLegendCondition::options() {
                ui.selectable_value(&mut rule.condition, *option, option.label());
            }
        });
    if chart_legend_condition_needs_value(rule.condition) {
        ui.add(
            egui::TextEdit::singleline(&mut rule.value)
                .hint_text(match rule.condition {
                    ChartLegendCondition::GreaterThan
                    | ChartLegendCondition::GreaterThanOrEqual
                    | ChartLegendCondition::LessThan
                    | ChartLegendCondition::LessThanOrEqual => "Numeric threshold",
                    ChartLegendCondition::BeforeDate
                    | ChartLegendCondition::OnOrBeforeDate
                    | ChartLegendCondition::AfterDate
                    | ChartLegendCondition::OnOrAfterDate => "Date Â· YYYY-MM-DD",
                    _ => "Matching text",
                })
                .char_limit(MAX_CHART_LEGEND_DESCRIPTION_BYTES)
                .desired_width((width * 0.3).clamp(80.0, 130.0)),
        );
    }
}

fn chart_legend_condition_needs_value(condition: ChartLegendCondition) -> bool {
    matches!(
        condition,
        ChartLegendCondition::Equal
            | ChartLegendCondition::NotEqual
            | ChartLegendCondition::GreaterThan
            | ChartLegendCondition::GreaterThanOrEqual
            | ChartLegendCondition::LessThan
            | ChartLegendCondition::LessThanOrEqual
            | ChartLegendCondition::BeforeDate
            | ChartLegendCondition::OnOrBeforeDate
            | ChartLegendCondition::AfterDate
            | ChartLegendCondition::OnOrAfterDate
            | ChartLegendCondition::Contains
            | ChartLegendCondition::DoesNotContain
            | ChartLegendCondition::StartsWith
            | ChartLegendCondition::EndsWith
    )
}

fn chart_legend_condition_expression_editor(
    ui: &mut egui::Ui,
    expression: &mut ChartLegendConditionExpression,
    id: egui::Id,
    depth: usize,
    width: f32,
) {
    match expression {
        ChartLegendConditionExpression::Condition(rule) => {
            chart_legend_condition_rule_editor(ui, rule, id, width);
        }
        ChartLegendConditionExpression::All(_) | ChartLegendConditionExpression::Any(_) => {
            let is_all = matches!(expression, ChartLegendConditionExpression::All(_));
            let mut join = is_all;
            egui::ComboBox::from_id_salt(id.with("join"))
                .selected_text(if join {
                    "Match all (AND)"
                } else {
                    "Match any (OR)"
                })
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut join, true, "Match all (AND)");
                    ui.selectable_value(&mut join, false, "Match any (OR)");
                });
            if join != is_all {
                let moved = match expression {
                    ChartLegendConditionExpression::All(children)
                    | ChartLegendConditionExpression::Any(children) => std::mem::take(children),
                    ChartLegendConditionExpression::Condition(_) => unreachable!(),
                };
                *expression = if join {
                    ChartLegendConditionExpression::All(moved)
                } else {
                    ChartLegendConditionExpression::Any(moved)
                };
            }
            let mut remove = Vec::new();
            let can_add_group = depth + 1 < MAX_CHART_LEGEND_CONDITION_DEPTH;
            let can_add_condition = chart_legend_condition_expression_leaf_count(expression)
                < MAX_CHART_LEGEND_CONDITIONS;
            let attribute_class = match &*expression {
                ChartLegendConditionExpression::All(children)
                | ChartLegendConditionExpression::Any(children) => {
                    children.iter().find_map(|child| match child {
                        ChartLegendConditionExpression::Condition(rule) => {
                            Some(rule.attribute_class.clone())
                        }
                        _ => None,
                    })
                }
                ChartLegendConditionExpression::Condition(_) => None,
            }
            .unwrap_or_default();
            let (children, _) = match expression {
                ChartLegendConditionExpression::All(children) => (children, true),
                ChartLegendConditionExpression::Any(children) => (children, false),
                ChartLegendConditionExpression::Condition(_) => unreachable!(),
            };
            let can_remove_child = children.len() > 1;
            for (index, child) in children.iter_mut().enumerate() {
                chart_legend_condition_expression_editor(
                    ui,
                    child,
                    id.with(index),
                    depth + 1,
                    width,
                );
                if can_remove_child && ui.small_button("Ã—").clicked() {
                    remove.push(index);
                }
            }
            for index in remove.into_iter().rev() {
                children.remove(index);
            }
            if ui
                .add_enabled(can_add_condition, egui::Button::new("ï¼‹ Condition"))
                .clicked()
            {
                children.push(ChartLegendConditionExpression::Condition(
                    ChartLegendConditionRule {
                        attribute_class: attribute_class.clone(),
                        condition: ChartLegendCondition::AnyValue,
                        value: String::new(),
                    },
                ));
            }
            if ui
                .add_enabled(can_add_group, egui::Button::new("ï¼‹ Group"))
                .clicked()
            {
                children.push(ChartLegendConditionExpression::All(vec![
                    ChartLegendConditionExpression::Condition(ChartLegendConditionRule {
                        attribute_class,
                        condition: ChartLegendCondition::AnyValue,
                        value: String::new(),
                    }),
                ]));
            }
        }
    }
}

fn chart_legend_condition_matches(
    condition: ChartLegendCondition,
    value: Option<&str>,
    expected: &str,
) -> bool {
    match (condition, value) {
        (ChartLegendCondition::AnyValue | ChartLegendCondition::IsSet, Some(_)) => true,
        (ChartLegendCondition::IsAbsent, None) => true,
        (ChartLegendCondition::Equal, Some(value)) => value == expected,
        (ChartLegendCondition::NotEqual, Some(value)) => value != expected,
        (ChartLegendCondition::GreaterThan, Some(value)) => {
            chart_numeric_comparison(value, expected)
                .is_some_and(|(value, threshold)| value > threshold)
        }
        (ChartLegendCondition::GreaterThanOrEqual, Some(value)) => {
            chart_numeric_comparison(value, expected)
                .is_some_and(|(value, threshold)| value >= threshold)
        }
        (ChartLegendCondition::LessThan, Some(value)) => chart_numeric_comparison(value, expected)
            .is_some_and(|(value, threshold)| value < threshold),
        (ChartLegendCondition::LessThanOrEqual, Some(value)) => {
            chart_numeric_comparison(value, expected)
                .is_some_and(|(value, threshold)| value <= threshold)
        }
        (ChartLegendCondition::BeforeDate, Some(value)) => chart_date_comparison(value, expected)
            .is_some_and(|(value, threshold)| value < threshold),
        (ChartLegendCondition::OnOrBeforeDate, Some(value)) => {
            chart_date_comparison(value, expected)
                .is_some_and(|(value, threshold)| value <= threshold)
        }
        (ChartLegendCondition::AfterDate, Some(value)) => chart_date_comparison(value, expected)
            .is_some_and(|(value, threshold)| value > threshold),
        (ChartLegendCondition::OnOrAfterDate, Some(value)) => {
            chart_date_comparison(value, expected)
                .is_some_and(|(value, threshold)| value >= threshold)
        }
        (ChartLegendCondition::Contains, Some(value)) => value.contains(expected),
        (ChartLegendCondition::DoesNotContain, Some(value)) => !value.contains(expected),
        (ChartLegendCondition::StartsWith, Some(value)) => value.starts_with(expected),
        (ChartLegendCondition::EndsWith, Some(value)) => value.ends_with(expected),
        _ => false,
    }
}

fn chart_numeric_comparison(value: &str, threshold: &str) -> Option<(f64, f64)> {
    let value = value.trim().parse::<f64>().ok()?;
    let threshold = threshold.trim().parse::<f64>().ok()?;
    (value.is_finite() && threshold.is_finite()).then_some((value, threshold))
}

fn chart_date_comparison(value: &str, threshold: &str) -> Option<(i64, i64)> {
    let ordinal = |value: &str| {
        let value = value.trim();
        (value.len() == 10)
            .then(|| parse_iso_date_ordinal(value))
            .flatten()
    };
    Some((ordinal(value)?, ordinal(threshold)?))
}

fn chart_legend_initial_position(
    case: &CaseFile,
    entries: &[ChartLegendEntry],
    truncated: bool,
) -> [f32; 2] {
    let font_size = 12.0_f32;
    let longest_description = entries
        .iter()
        .map(|entry| entry.description.chars().count())
        .max()
        .unwrap_or(12)
        .max("Chart legend".chars().count()) as f32;
    let width = (longest_description * font_size * 0.58 + 44.0).clamp(128.0, 860.0);
    let footer_rows = if truncated { 1.0 } else { 0.0 };
    let height = font_size * 1.5 * (entries.len() as f32 + 1.0 + footer_rows) + 20.0;
    let half_width = width / 2.0 / 900.0;
    let half_height = height / 2.0 / 800.0;
    let minimum_x = (half_width + 0.025).min(0.5);
    let maximum_x = 1.0 - minimum_x;
    let minimum_y = (half_height + 0.025).min(0.5);
    let maximum_y = 1.0 - minimum_y;
    let mut best_position = [minimum_x, minimum_y];
    let mut best_score = usize::MAX;
    for row in 0..5 {
        let y = minimum_y + (maximum_y - minimum_y) * row as f32 / 4.0;
        for column in 0..5 {
            let x = minimum_x + (maximum_x - minimum_x) * column as f32 / 4.0;
            let mut score = case
                .entities
                .iter()
                .filter(|entity| {
                    (entity.x - x).abs() < half_width + 0.035
                        && (entity.y - y).abs() < half_height + 0.035
                })
                .count()
                + case
                    .labels
                    .iter()
                    .filter(|label| {
                        (label.x - x).abs() < half_width + 0.035
                            && (label.y - y).abs() < half_height + 0.035
                    })
                    .count();
            let overlaps_navigator = x + half_width > 0.82
                && x - half_width < 1.0
                && y - half_height < 0.2
                && y + half_height > 0.0;
            if overlaps_navigator {
                score += 10_000;
            }
            if score < best_score {
                best_score = score;
                best_position = [x, y];
            }
        }
    }
    best_position
}

fn normalize_chart_viewports(case: &mut CaseFile) {
    case.active_chart_zoom = clamp_chart_zoom(case.active_chart_zoom);
    case.active_chart_pan = [
        if case.active_chart_pan[0].is_finite() {
            case.active_chart_pan[0]
        } else {
            0.0
        },
        if case.active_chart_pan[1].is_finite() {
            case.active_chart_pan[1]
        } else {
            0.0
        },
    ];
    for chart in &mut case.chart_tabs {
        chart.zoom = clamp_chart_zoom(chart.zoom);
        chart.pan = [
            if chart.pan[0].is_finite() {
                chart.pan[0]
            } else {
                0.0
            },
            if chart.pan[1].is_finite() {
                chart.pan[1]
            } else {
                0.0
            },
        ];
    }
}

fn default_chart_title() -> String {
    "Chart 1".into()
}

fn is_generated_chart_title(title: &str) -> bool {
    title.strip_prefix("Chart ").is_some_and(|number| {
        !number.is_empty() && number.bytes().all(|byte| byte.is_ascii_digit())
    })
}

#[derive(Clone, Serialize, Deserialize)]
struct SavedPath {
    id: Uuid,
    name: String,
    #[serde(default)]
    chart_id: Option<Uuid>,
    start_entity_id: Uuid,
    end_entity_id: Uuid,
    follow_directions: bool,
    #[serde(default)]
    time_flow: PathTimeFlow,
    use_timeline_range: bool,
}

#[derive(Clone, Serialize, Deserialize)]
struct SavedSelectionSet {
    id: Uuid,
    name: String,
    #[serde(default)]
    chart_id: Option<Uuid>,
    entity_ids: Vec<Uuid>,
}

#[derive(Clone, Serialize, Deserialize)]
struct SavedPathPackage {
    format: String,
    schema_version: u32,
    path: SavedPathPackageDefinition,
}

#[derive(Clone, Serialize, Deserialize)]
struct SavedPathPackageDefinition {
    name: String,
    start: SavedPathEndpoint,
    end: SavedPathEndpoint,
    follow_directions: bool,
    #[serde(default)]
    time_flow: PathTimeFlow,
    #[serde(default)]
    use_timeline_range: bool,
}

#[derive(Clone, Serialize, Deserialize)]
struct SavedPathEndpoint {
    id: Uuid,
    name: String,
    kind: String,
}

struct DelimitedImportInspection {
    headers: Vec<String>,
    preview: Vec<Vec<String>>,
    record_count: usize,
}

type DelimitedImportPrepared =
    Result<(usize, usize, usize, Vec<Entity>, Vec<Link>, Option<String>), (Option<u64>, String)>;

struct DelimitedImportCompletion {
    target_chart_id: Uuid,
    target_case_path: String,
    target_graph_revision: u64,
    import_path: String,
    import_into_new_chart: bool,
    fit_imported_chart: bool,
    adopt_imported_chart_title: bool,
    remember_import_design_source: bool,
    selected_import_spec: Option<Uuid>,
    interchange: Option<InterchangeApplyMetadata>,
    result: DelimitedImportPrepared,
}

struct DelimitedImportSnapshot {
    target_chart_id: Uuid,
    target_case_path: String,
    target_graph_revision: u64,
    import_path: String,
    mapping: ImportColumnMapping,
    ingest_source_override: Option<String>,
    import_into_new_chart: bool,
    fit_imported_chart: bool,
    adopt_imported_chart_title: bool,
    remember_import_design_source: bool,
    selected_import_spec: Option<Uuid>,
    interchange: Option<InterchangeApplyMetadata>,
    immutable_sources: HashSet<String>,
    entities: Vec<Entity>,
    links: Vec<Link>,
    entity_cursor: usize,
    link_cursor: usize,
}

struct InterchangeApplyMetadata {
    source_format: String,
    chart_labels: Vec<ChartLabel>,
    source_catalogs: Vec<serde_json::Value>,
    chart_title: Option<String>,
    temporary_path: Option<PathBuf>,
}

type DelimitedImportWorker = Receiver<DelimitedImportCompletion>;

type InterchangeImportWorkerResult = (Uuid, &'static str, Result<InterchangeImportPayload, String>);

struct InterchangeImportWorker {
    receiver: Receiver<InterchangeImportWorkerResult>,
    cancellation: Arc<AtomicBool>,
}

impl InterchangeImportWorker {
    fn cancel(&self) {
        self.cancellation.store(true, Ordering::Relaxed);
    }

    fn cancellation_requested(&self) -> bool {
        self.cancellation.load(Ordering::Relaxed)
    }

    fn try_recv(&self) -> Result<InterchangeImportWorkerResult, mpsc::TryRecvError> {
        self.receiver.try_recv()
    }

    #[cfg(test)]
    fn recv_timeout(
        &self,
        timeout: Duration,
    ) -> Result<InterchangeImportWorkerResult, mpsc::RecvTimeoutError> {
        self.receiver.recv_timeout(timeout)
    }
}

const INTERCHANGE_IMPORT_CANCELLED: &str = "interchange import cancelled";

fn check_interchange_import_cancelled(cancellation: Option<&AtomicBool>) -> Result<(), String> {
    if cancellation.is_some_and(|cancel| cancel.load(Ordering::Relaxed)) {
        Err(INTERCHANGE_IMPORT_CANCELLED.into())
    } else {
        Ok(())
    }
}

type CaseLoadWorkerResult = (String, Result<(CaseFile, String, [u64; 2]), String>);
type CaseOpenDirectoryResult = (PathBuf, Result<(Vec<(PathBuf, bool)>, bool), String>);

struct CancellableCaseReader<R> {
    inner: R,
    cancellation: Arc<AtomicBool>,
    progress: Arc<AtomicUsize>,
}

impl<R> CancellableCaseReader<R> {
    fn new(inner: R, cancellation: Arc<AtomicBool>, progress: Arc<AtomicUsize>) -> Self {
        Self {
            inner,
            cancellation,
            progress,
        }
    }
}

impl<R: Read> Read for CancellableCaseReader<R> {
    fn read(&mut self, buffer: &mut [u8]) -> std::io::Result<usize> {
        if self.cancellation.load(Ordering::Acquire) {
            self.progress.store(3, Ordering::Release);
            return Err(std::io::Error::new(
                std::io::ErrorKind::Interrupted,
                "case load canceled",
            ));
        }
        self.inner.read(buffer)
    }
}

fn read_case_open_directory(
    directory: &Path,
    cancellation: &AtomicBool,
) -> Result<(Vec<(PathBuf, bool)>, bool), String> {
    let entries = fs::read_dir(directory).map_err(|error| error.to_string())?;
    let mut visible = Vec::new();
    let mut truncated = false;
    for (scanned, entry) in entries.enumerate() {
        if cancellation.load(Ordering::Acquire) {
            return Err("folder scan canceled".into());
        }
        if scanned >= 20_000 {
            truncated = true;
            break;
        }
        let Ok(entry) = entry else { continue };
        let path = entry.path();
        let is_directory = path.is_dir();
        let is_case_file = path
            .extension()
            .is_some_and(|extension| extension.eq_ignore_ascii_case("json"));
        if is_directory || is_case_file {
            visible.push((path, is_directory));
        }
    }
    visible.sort_by(|(path_a, directory_a), (path_b, directory_b)| {
        directory_b.cmp(directory_a).then_with(|| {
            path_a
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .to_lowercase()
                .cmp(
                    &path_b
                        .file_name()
                        .unwrap_or_default()
                        .to_string_lossy()
                        .to_lowercase(),
                )
        })
    });
    if visible.len() > 2_000 {
        visible.truncate(2_000);
        truncated = true;
    }
    Ok((visible, truncated))
}

struct App {
    case: CaseFile,
    selected: Option<Uuid>,
    selected_entities: HashSet<Uuid>,
    drag_entity_origins: HashMap<Uuid, (f32, f32)>,
    selected_chart_label: Option<Uuid>,
    chart_label_creation_armed: bool,
    chart_label_drag_origin: Option<(Uuid, f32, f32)>,
    query: String,
    chart_search_scope: ChartSearchScope,
    chart_search_all_charts: bool,
    status: String,
    show_timeline: bool,
    timeline_range: Option<(i64, i64)>,
    timeline_brush_anchor: Option<i64>,
    chart_zoom: f32,
    chart_canvas_aspect: f32,
    analysis_pane_width: f32,
    chart_pan: egui::Vec2,
    chart_pan_origin: egui::Vec2,
    chart_focus: Option<Uuid>,
    chart_focus_link: Option<usize>,
    chart_fit_entities: Option<Vec<Uuid>>,
    chart_fit_path: Option<Vec<Uuid>>,
    chart_focus_group: Option<HashSet<Uuid>>,
    chart_focus_group_revision: u64,
    chart_focus_group_covers_chart: bool,
    network_groups: Option<std::sync::Arc<Vec<Vec<Uuid>>>>,
    community_analysis: Option<std::sync::Arc<CommunityAnalysis>>,
    topology_portal_route_selection: DensePortalRouteSelection,
    topology_graph_overview_cache: Option<DenseCommunityGraphOverviewCache>,
    topology_graph_overview_worker: Option<Receiver<DenseCommunityGraphOverviewWorkerResult>>,
    topology_navigator_graph_overview_cache: Option<DenseCommunityGraphOverviewCache>,
    topology_navigator_overview_deferred: bool,
    community_graph_edge_offset: usize,
    show_all_topology_edges: bool,
    preserve_topology_sccs: bool,
    chart_topology_focus: Option<HashSet<usize>>,
    topology_focus_min_level: Option<usize>,
    topology_focus_render_data: Option<std::sync::Arc<DenseTopologyFocusRenderData>>,
    topology_focus_worker: Option<Receiver<DenseTopologyFocusRenderData>>,
    selected_community_interaction: Option<(usize, usize)>,
    network_bridges: Option<std::sync::Arc<Vec<(Uuid, usize)>>>,
    network_proximity_analysis: Option<(Uuid, std::sync::Arc<proximity::Analysis>)>,
    proximity_analysis_snapshot: Option<ProximityAnalysisSnapshot>,
    proximity_analysis_worker: Option<Receiver<ProximityAnalysisWorkerResult>>,
    community_analysis_worker: Option<Receiver<CommunityAnalysisWorkerResult>>,
    open_topology_after_case_load: bool,
    selected_proximity_group: Option<usize>,
    selected_proximity_interaction: Option<(usize, usize)>,
    analysis_method_card: Option<(Uuid, NetworkAnalysisMethodCard)>,
    chart_navigator_dragging: bool,
    new_link_from: Option<Uuid>,
    new_link_to: Option<Uuid>,
    new_link_from_search: String,
    new_link_to_search: String,
    new_link_label: String,
    link_creation_armed: bool,
    link_creation_from: Option<Uuid>,
    new_entity_type_text: String,
    new_link_type_text: String,
    import_path: String,
    import_into_new_chart: bool,
    import_ingest_source_override: Option<String>,
    delimited_import_counts: Option<(usize, usize, usize)>,
    import_headers: Vec<String>,
    import_preview: Vec<Vec<String>>,
    import_record_count: usize,
    import_inspection_worker: Option<Receiver<Result<DelimitedImportInspection, String>>>,
    import_inspection_cancel: Option<Arc<AtomicBool>>,
    import_inspection_progress: Option<Arc<std::sync::atomic::AtomicUsize>>,
    delimited_import_worker: Option<DelimitedImportWorker>,
    delimited_import_cancel: Option<Arc<AtomicBool>>,
    delimited_import_progress: Option<Arc<AtomicUsize>>,
    delimited_import_snapshot: Option<DelimitedImportSnapshot>,
    pending_interchange_metadata: Option<InterchangeApplyMetadata>,
    background_imports_enabled: bool,
    interchange_import_worker: Option<InterchangeImportWorker>,
    anx_import_worker: Option<Receiver<(Uuid, Result<InterchangeImportPayload, String>)>>,
    xslt_import_worker: Option<Receiver<(Uuid, Result<InterchangeImportPayload, String>)>>,
    xslt_stylesheet_path: String,
    import_column_mapping: ImportColumnMapping,
    import_spec_name: String,
    import_design_package_path: String,
    import_design_package_name: String,
    import_design_replace_selected: bool,
    selected_import_spec: Option<Uuid>,
    remember_import_design_source: bool,
    pending_import_design_source: Option<Uuid>,
    show_import_wizard: bool,
    export_path: String,
    graphml_export_path: String,
    graphml_include_source_catalog: bool,
    kml_export_path: String,
    anx_export_path: String,
    selected_link: Option<usize>,
    show_all_relationship_labels: bool,
    chart_link_overlap_point: Option<egui::Pos2>,
    chart_link_overlap_candidates: Vec<usize>,
    chart_link_overlap_cycle: usize,
    page: WorkspacePage,
    entity_sort: EntitySort,
    chart_entity_index_cache: Option<(Uuid, u64, Arc<HashMap<Uuid, usize>>)>,
    chart_entity_index_worker: Option<ChartEntityIndexWorker>,
    chart_entity_order_cache: Option<(Uuid, EntitySort, u64, Arc<Vec<usize>>)>,
    chart_entity_order_snapshot: Option<ChartEntityOrderSnapshot>,
    chart_entity_order_worker: Option<ChartEntityOrderWorker>,
    chart_coordinate_cache: Option<(Uuid, ChartCoordinateMap)>,
    chart_entity_position_cache: Option<ChartEntityPositionCache>,
    chart_entity_position_worker: Option<ChartEntityPositionWorker>,
    dense_entity_overview_worker: Option<DenseEntityOverviewWorker>,
    chart_relationship_type_cache: Option<(Uuid, u64, Option<Uuid>, Arc<Vec<String>>)>,
    chart_relationship_type_build: Option<ChartRelationshipTypeBuildState>,
    chart_creation_options_build: Option<ChartCreationOptionsBuildState>,
    path_entity_candidate_cache: Option<PathEntityCandidateCache>,
    most_connected_analysis_cache: Option<MostConnectedAnalysisCache>,
    most_connected_analysis_snapshot: Option<MostConnectedAnalysisSnapshot>,
    most_connected_analysis_worker: Option<MostConnectedAnalysisWorker>,
    most_connected_graph_revision: u64,
    timeline_domain_cache: Option<TimelineDateCache>,
    timeline_event_cache: Option<(Uuid, u64, [u32; 4], Vec<TimelineEventBucket>)>,
    timeline_active_entity_cache: Option<(Uuid, u64, (i64, i64), std::sync::Arc<HashSet<Uuid>>)>,
    chart_creation_options_cache: Option<ChartCreationOptionsCache>,
    theme_line_event_cache: Option<ThemeLineEventCache>,
    focused_route_cache: Option<FocusedRouteCache>,
    connected_entity_counts_cache: Option<ConnectedEntityCountsCache>,
    linked_entity_panel_cache: Option<LinkedEntityPanelCache>,
    selected_item_linked_records_cache: Option<SelectedItemLinkedRecordsCache>,
    linked_entity_rows_progress: Option<LinkedEntityRowsProgress>,
    linked_entity_rows_worker: Option<LinkedEntityRowsWorker>,
    proximity_entity_names_cache: Option<ProximityEntityNamesCache>,
    bridge_incident_records_cache: Option<BridgeIncidentRecordsCache>,
    path_pair_records_cache: Option<PathPairRecordsCache>,
    most_connected_measure: MostConnectedMeasure,
    most_connected_relationship: Option<String>,
    linked_search_depth: u8,
    linked_search_follow_directions: bool,
    layout_mode: LayoutMode,
    layout_iterations: usize,
    layout_worker: Option<Receiver<CommunityLayoutWorkerResult>>,
    layout_restore: Option<CommunityLayoutRestoreSnapshot>,
    link_sort: LinkSort,
    link_table_view: LinkTableView,
    connections_pair_filter: Option<(Uuid, Uuid)>,
    connections_table_cache: Option<ConnectionTableCache>,
    connections_table_worker: Option<ConnectionTableWorker>,
    connections_table_snapshot: Option<ConnectionTableSnapshot>,
    data_query: String,
    data_source_filter: Option<String>,
    connections_for_selected: bool,
    connections_within_timeline_range: bool,
    path_start: Option<Uuid>,
    path_end: Option<Uuid>,
    path_entity_filter: String,
    saved_path_name: String,
    selection_set_name: String,
    saved_path_package_path: String,
    saved_path_import_name: String,
    path_follow_directions: bool,
    path_time_flow: PathTimeFlow,
    path_use_timeline_range: bool,
    path_timeline_range: Option<(i64, i64)>,
    path_result: Vec<Uuid>,
    path_link_result: Vec<usize>,
    path_analysis_worker: Option<PathAnalysisWorker>,
    case_load_worker: Option<Receiver<CaseLoadWorkerResult>>,
    case_load_cancellation: Option<Arc<AtomicBool>>,
    case_load_progress: Option<Arc<AtomicUsize>>,
    case_path: String,
    case_path_input: String,
    show_case_open_dialog: bool,
    case_open_directory: String,
    case_open_entries: Vec<(PathBuf, bool)>,
    case_open_directory_worker: Option<Receiver<CaseOpenDirectoryResult>>,
    case_open_directory_cancel: Option<Arc<AtomicBool>>,
    case_open_directory_loading: bool,
    case_open_directory_error: Option<String>,
    case_open_entries_truncated: bool,
    saved_case_fingerprint: Option<[u64; 2]>,
    case_dirty_hint: bool,
    disk_case_json: Option<String>,
    case_disk_signature: Option<(u64, SystemTime)>,
    case_disk_check_at: Instant,
    external_case_update: bool,
    external_scheduled_run_id: Option<Uuid>,
    pending_external_run_review: Option<Uuid>,
    pending_case_action: Option<PendingCaseAction>,
    pending_case_action_scale_confirmation: bool,
    pending_chart_delete: Option<Uuid>,
    command_palette_open: bool,
    command_palette_query: String,
    command_palette_selection: usize,
    data_mode: DataMode,
    merge_candidate: Option<(Uuid, Uuid)>,
    duplicate_candidates: Vec<(Uuid, Uuid)>,
    sql_path: String,
    sql_series: String,
    sql_query: String,
    sql_parameter_text: String,
    sql_saved_search_id: Option<Uuid>,
    sql_loaded_saved_search_id: Option<Uuid>,
    sql_saved_search_name: String,
    sql_saved_search_package_import_path: String,
    sql_saved_search_package_export_path: String,
    sql_saved_search_package_import_name: String,
    sql_saved_search_package_import_database: String,
    sql_saved_search_package_import_series: String,
    sql_seed_parameter_name: String,
    sql_review_dynamic_seed_parameter_name: Option<String>,
    sql_seed_identity_key: String,
    sql_seed_query_mode: bool,
    sql_seed_page_offset: usize,
    sql_cleared_parameter_draft: Option<(String, String)>,
    sql_validation_preview: Option<SqlValidationPreview>,
    sql_skipped_endpoints: Vec<SkippedSqlEndpoint>,
    sql_validation_preview_regressions_only: bool,
    sql_schema_templates: SqlSchemaTemplates,
    sql_schema_objects: Vec<serde_json::Value>,
    sql_schema_object_fingerprints: Vec<SqliteSchemaObjectFingerprint>,
    sql_schema_filter: String,
    sql_schema_template_index: usize,
    sql_schema_template_source: Option<(String, String)>,
    automation_repair_context: Option<(Option<Uuid>, String, Option<String>)>,
    automation_job_filter: String,
    automation_run_filter: String,
    automation_run_trigger_filter: String,
    automation_run_note_drafts: HashMap<Uuid, String>,
    automation_run_parameter_text: String,
    automation_preflight_require_usable_connections: bool,
    automation_preflight_require_unchanged_schema: bool,
    automation_job_import_path: String,
    automation_job_export_path: String,
    automation_job_import_name: String,
    automation_job_import_chart: String,
    automation_job_import_database_path: String,
    automation_job_import_series: String,
    automation_job_import_parameter_text: String,
    automation_failed_runs_only: bool,
    automation_schema_adaptation_only: bool,
    automation_schema_stability_only: bool,
    automation_runs_needing_review: bool,
    automation_runs_with_unreviewed_regressions: bool,
    sql_snapshot_source: Option<String>,
    sql_snapshot_index: Option<usize>,
    sql_snapshot_filter: String,
    sql_comparison_baseline_id: Option<Uuid>,
    sql_delta_filter: SnapshotDeltaFilter,
    sql_delta_search: String,
    sql_source_focus: Option<String>,
    automation_job_name: String,
    automation_job_chart_id: Uuid,
    automation_query_timeout_minutes: u16,
    automation_minimum_connections: usize,
    automation_minimum_confidence: Option<u8>,
    automation_maximum_connections: Option<usize>,
    automation_maximum_regressions: Option<usize>,
    automation_maximum_added_connections: Option<usize>,
    automation_maximum_connection_property_changes: Option<usize>,
    automation_maximum_entity_property_changes: Option<usize>,
    automation_maximum_skipped_rows: Option<usize>,
    automation_require_unchanged_schema: bool,
    editing_automation_job: Option<Uuid>,
    automation_duplicate_draft: Option<Uuid>,
    automation_editor_before_edit: Option<(
        String,
        String,
        String,
        String,
        String,
        usize,
        u16,
        Option<u8>,
        Option<usize>,
        Option<usize>,
        Option<usize>,
        Option<usize>,
        Option<usize>,
        Option<usize>,
        bool,
        Uuid,
    )>,
    automation_worker: Option<Receiver<Result<AutomationWorkerResult, String>>>,
    automation_progress: Option<Arc<Mutex<String>>>,
    sql_plan_worker: Option<Receiver<SqlPlanResult>>,
    sql_plan_result: Option<SqlPlanResult>,
    sql_entity_source_worker: Option<Receiver<SqlEntitySourceLookupMessage>>,
    sql_entity_source_request: Option<SqlEntitySourceLookupRequest>,
    sql_entity_source_cancel: Option<Arc<AtomicBool>>,
    sql_entity_source_progress: Option<Arc<Mutex<String>>>,
    sql_entity_source_result: Option<(Uuid, Result<SqlEntitySourceRows, String>)>,
    sql_schema_worker: Option<Receiver<(Uuid, String, String, SqlSchemaInspection)>>,
    sql_schema_request: Option<(Uuid, String, String)>,
    sql_lock_retry_count: usize,
    sql_query_timeout_minutes: u16,
    automation_schedule: String,
    automation_schedule_time: String,
    automation_schedule_weekday: u8,
    automation_schedule_month_day: u8,
    automation_schedule_require_usable_connections: bool,
    automation_chart_export_dir: String,
    automation_schedule_message: Option<(String, AutomationScheduleResult, String)>,
    automation_schedule_target_path: Option<String>,
    automation_schedule_progress: Option<Arc<Mutex<String>>>,
    automation_schedule_worker: Option<Receiver<(String, Result<String, String>)>>,
    automation_preflight_cancel: Option<Arc<AtomicBool>>,
    automation_cancel: Arc<AtomicBool>,
    close_after_automation: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum AutomationScheduleResult {
    Pass,
    Warning,
    Failure,
}

enum AutomationWorkerResult {
    SavedCase {
        case: CaseFile,
        disk_case_json: String,
        status: String,
        selected_snapshot: Option<(String, usize)>,
        selected_link: Option<usize>,
        chart_fit_entities: Option<Vec<Uuid>>,
    },
    FailedCase {
        case: CaseFile,
        disk_case_json: String,
        error: String,
        selected_snapshot: Option<(String, usize)>,
        selected_link: Option<usize>,
        chart_fit_entities: Option<Vec<Uuid>>,
    },
    UnsavedCase {
        case: CaseFile,
        status: String,
        selected_snapshot: Option<(String, usize)>,
        selected_link: Option<usize>,
        chart_fit_entities: Option<Vec<Uuid>>,
    },
    Validation {
        preview: Option<SqlValidationPreview>,
        status: String,
    },
}

struct SqlUiRequest {
    database_path: String,
    series: String,
    query: String,
    parameter_text: String,
    minimum_connections: usize,
    minimum_confidence: Option<u8>,
    maximum_connections: Option<usize>,
    maximum_regressions: Option<usize>,
    maximum_added_connections: Option<usize>,
    maximum_connection_property_changes: Option<usize>,
    maximum_entity_property_changes: Option<usize>,
    maximum_skipped_rows: Option<usize>,
    query_timeout_minutes: u16,
    data_mode: DataMode,
    editing_job: Option<Uuid>,
    seeded_query: bool,
    seed_page_offset: usize,
    selected_seed_facts: Vec<ConnectionFact>,
    seed_review_filter: String,
    seed_review_token: Uuid,
}

#[derive(Clone, Serialize, Deserialize)]
struct ImportSpecification {
    id: Uuid,
    name: String,
    #[serde(default)]
    mapping: ImportColumnMapping,
    #[serde(default)]
    header_signature: Vec<String>,
    #[serde(default)]
    last_source_path: Option<String>,
}

#[derive(Default)]
struct GraphMlRecord {
    id: String,
    source: String,
    target: String,
    directed: Option<bool>,
    data: HashMap<String, String>,
}

#[derive(Default)]
struct AnxItemBuilder {
    id: String,
    label: String,
    x_position: Option<String>,
    end_x: Option<String>,
    end_y: Option<String>,
    date: Option<String>,
    entity: Option<AnxEntityBuilder>,
    link: Option<AnxLinkBuilder>,
    attributes: Vec<(String, String)>,
}

#[derive(Default)]
struct AnxEntityBuilder {
    entity_id: String,
    identity: String,
    label_is_identity: bool,
    representation: String,
    kind: String,
    color: Option<String>,
}

#[derive(Default)]
struct AnxLinkBuilder {
    end1_id: String,
    end2_id: String,
    kind: String,
    strength_id: String,
    directed: Option<bool>,
    date: String,
}

struct AnxPendingLabel {
    label: ChartLabel,
    x: Option<f32>,
    y: Option<f32>,
}

struct GraphMlGraphContext {
    default_directed: bool,
    parent_node_id: Option<String>,
}

#[derive(Default)]
struct GraphMlDocument {
    default_directed: bool,
    graph_data: HashMap<String, String>,
    source_catalogs: Vec<serde_json::Value>,
    nodes: Vec<GraphMlRecord>,
    edges: Vec<GraphMlRecord>,
}

struct InterchangeImportPayload {
    csv_bytes: Vec<u8>,
    source_catalogs: Vec<serde_json::Value>,
    chart_labels: Vec<ChartLabel>,
    has_chart_items: bool,
    chart_title: Option<String>,
}

#[derive(Clone, Default)]
struct KmlPlacemark {
    id: String,
    name: String,
    description: String,
    folder_path: String,
    data: HashMap<String, String>,
    geometries: Vec<KmlGeometryRecord>,
}

#[derive(Clone)]
struct KmlGeometryRecord {
    kind: KmlGeometry,
    coordinates: String,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum KmlGeometry {
    Point,
    LineString,
}

#[derive(Clone, Copy)]
enum KmlTextTarget {
    DocumentName,
    FolderName,
    Name,
    Description,
    Coordinates,
    DataValue,
}

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
struct ImportColumnMapping {
    trim_whitespace: bool,
    row_filters: Vec<ImportRowFilter>,
    value_transforms: Vec<ImportValueTransform>,
    source: String,
    target: String,
    source_type: String,
    target_type: String,
    relationship: String,
    date: String,
    confidence: String,
    direction: String,
    connection_id: String,
    notes: String,
    source_notes: String,
    source_reference: String,
    ingest_source: String,
    record_type: String,
    source_entity_id: String,
    target_entity_id: String,
    source_external_ids: String,
    target_external_ids: String,
    source_detail: String,
    target_detail: String,
    source_aliases: String,
    target_aliases: String,
    source_merged_records: String,
    target_merged_records: String,
    source_representation: String,
    target_representation: String,
    source_color: String,
    target_color: String,
    source_x: String,
    source_y: String,
    target_x: String,
    target_y: String,
    source_position_locked: String,
    target_position_locked: String,
    entity_attributes: Vec<ImportAttributeMapping>,
    connection_attributes: Vec<ImportConnectionAttributeMapping>,
}

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
struct ImportValueTransform {
    column: String,
    operation: ImportTransformOperation,
    find: String,
    replace: String,
}

#[derive(Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
enum ImportTransformOperation {
    #[default]
    Replace,
    ReplaceExact,
    Lowercase,
    Uppercase,
}

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
struct ImportRowFilter {
    column: String,
    operator: ImportFilterOperator,
    value: String,
}

#[derive(Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
enum ImportFilterOperator {
    #[default]
    Equals,
    Contains,
    IsEmpty,
    IsNotEmpty,
}

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
struct ImportAttributeMapping {
    column: String,
    key: String,
    source: bool,
}

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
struct ImportConnectionAttributeMapping {
    column: String,
    key: String,
}

#[derive(PartialEq, Clone, Copy)]
enum WorkspacePage {
    Chart,
    Data,
}

#[derive(Clone, Copy)]
enum PendingCaseAction {
    Open,
    New,
}

#[derive(PartialEq, Clone, Copy)]
enum DataMode {
    Entities,
    Relationships,
    Sources,
    SqlRegressions,
    Automation,
}

#[derive(Clone, Copy)]
enum QuickCommand {
    OpenCase,
    NewCase,
    Chart,
    FitChart,
    Timeline,
    Connections,
    SqlReview,
    Automation,
    Entities,
    Sources,
    SearchChart,
    NewChart,
    LoadSavedSqlSearch(Uuid),
    ReviewSqlSnapshot(usize),
    ReviewAutomationRun(Uuid),
    OpenChart(Uuid),
    ReinspectImportDesign(Uuid),
}

fn quick_command_matches(query: &str, label: &str, keywords: &str) -> bool {
    let terms = query
        .split_whitespace()
        .map(str::to_ascii_lowercase)
        .collect::<Vec<_>>();
    if terms.is_empty() {
        return true;
    }
    let searchable = format!(
        "{} {}",
        label.to_ascii_lowercase(),
        keywords.to_ascii_lowercase()
    );
    terms.iter().all(|term| searchable.contains(term))
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
enum EntitySort {
    Name,
    Type,
    Connections,
}

#[cfg(test)]
fn compare_casefolded(first: &str, second: &str) -> std::cmp::Ordering {
    first
        .chars()
        .flat_map(char::to_lowercase)
        .cmp(second.chars().flat_map(char::to_lowercase))
}

#[derive(Default, PartialEq, Clone, Copy)]
enum ChartSearchScope {
    #[default]
    All,
    Entities,
    Relationships,
}

#[derive(Debug, Default, PartialEq, Eq, Hash, Clone, Copy)]
enum MostConnectedMeasure {
    #[default]
    ConnectedEntities,
    LinkRecords,
    IncomingLinks,
    OutgoingLinks,
}

#[derive(PartialEq, Clone, Copy)]
enum LayoutMode {
    Connectivity,
    CentralEntity,
    EntityType,
    Hierarchy,
    Grid,
    ThemeLineEventDates,
    CommunityForce,
}

#[derive(PartialEq, Eq, Clone, Copy)]
enum LinkSort {
    RecordId,
    Source,
    Date,
    Relationship,
    Target,
    Confidence,
    SourceReference,
}

#[derive(PartialEq, Eq, Clone, Copy)]
enum LinkTableView {
    Connections,
    LinkRecords,
}

#[derive(Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum PathTimeFlow {
    #[default]
    Any,
    Forward,
    Backward,
}

#[derive(Clone, Copy, PartialEq)]
enum DeltaKind {
    Removed,
    ConfidenceDeclined,
    DateChanged,
    EntityIdentityChanged,
    EntityAttributesChanged,
    ConnectionAttributesChanged,
    Updated,
    DirectionChanged,
    EvidenceChanged,
    SourceNotesChanged,
    Added,
    ConfidenceIncreased,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum SnapshotDeltaFilter {
    All,
    Regressions,
    EntityIdentity,
    EntityProperties,
    Direction,
    Evidence,
    SourceNotes,
    ConnectionProperties,
    Other,
}

#[derive(Clone)]
struct ConnectionDelta {
    kinds: Vec<DeltaKind>,
    connection: ConnectionFact,
    previous_connection: Option<ConnectionFact>,
    previous_confidence: Option<u8>,
    previous_date: Option<String>,
}

impl Default for App {
    fn default() -> Self {
        let data_dir = app_data_dir();
        let default_case_path = data_dir.join("harbor-light.case.json");
        let mut case = demo_case();
        let mut case_path = default_case_path.to_string_lossy().into_owned();
        let mut disk_case_json = None;
        let mut fit_initial_chart = true;
        let status = match initialize_user_data(&data_dir) {
            Ok(()) => {
                if default_case_path.exists() {
                    match fs::read_to_string(&default_case_path)
                        .map_err(|error| error.to_string())
                        .and_then(|contents| {
                            let saved_case = serde_json::from_str::<CaseFile>(&contents)
                                .map_err(|error| error.to_string())?;
                            Ok((saved_case, contents))
                        }) {
                        Ok((mut saved_case, contents)) => {
                            normalize_snapshot_database_paths(&mut saved_case, &case_path);
                            fit_initial_chart = chart_view_needs_initial_fit(&saved_case);
                            case = saved_case;
                            disk_case_json = Some(contents);
                            "SAVED CASE RESTORED".into()
                        }
                        Err(error) => {
                            case_path = data_dir
                                .join("untitled.case.json")
                                .to_string_lossy()
                                .into_owned();
                            format!("DEFAULT CASE LOAD FAILED Â· {error} Â· ORIGINAL FILE PRESERVED")
                        }
                    }
                } else {
                    "SAMPLE CASE READY Â· SAVE TO KEEP YOUR CHANGES".into()
                }
            }
            Err(error) => format!("USER DATA SETUP FAILED Â· {error}"),
        };
        let saved_case_fingerprint = case_fingerprint(&case).ok();
        let initial_chart_zoom = clamp_chart_zoom(case.active_chart_zoom);
        let analysis_pane_width = load_analysis_pane_width(&data_dir);
        let initial_chart_pan = chart_pan_from_saved(case.active_chart_pan);
        let initial_editor_chart_id = case.active_chart_id;
        let initial_chart_fit_entities =
            fit_initial_chart.then(|| case.entities.iter().map(|entity| entity.id).collect());
        let case_disk_signature = case_disk_signature(Path::new(&case_path));
        Self {
            case,
            selected: None,
            selected_entities: HashSet::new(),
            drag_entity_origins: HashMap::new(),
            selected_chart_label: None,
            chart_label_creation_armed: false,
            chart_label_drag_origin: None,
            query: String::new(),
            chart_search_scope: ChartSearchScope::All,
            chart_search_all_charts: false,
            status,
            show_timeline: false,
            timeline_range: None,
            timeline_brush_anchor: None,
            chart_zoom: initial_chart_zoom,
            chart_canvas_aspect: 1.6,
            analysis_pane_width,
            chart_pan: initial_chart_pan,
            chart_pan_origin: egui::Vec2::ZERO,
            chart_focus: None,
            chart_focus_link: None,
            chart_fit_entities: initial_chart_fit_entities,
            chart_fit_path: None,
            chart_focus_group: None,
            chart_focus_group_revision: 0,
            chart_focus_group_covers_chart: false,
            network_groups: None,
            community_analysis: None,
            topology_portal_route_selection: DensePortalRouteSelection::default(),
            topology_graph_overview_cache: None,
            topology_graph_overview_worker: None,
            topology_navigator_graph_overview_cache: None,
            topology_navigator_overview_deferred: false,
            community_graph_edge_offset: 0,
            show_all_topology_edges: false,
            preserve_topology_sccs: false,
            chart_topology_focus: None,
            topology_focus_min_level: None,
            topology_focus_render_data: None,
            topology_focus_worker: None,
            selected_community_interaction: None,
            network_bridges: None,
            network_proximity_analysis: None,
            proximity_analysis_snapshot: None,
            proximity_analysis_worker: None,
            community_analysis_worker: None,
            open_topology_after_case_load: false,
            selected_proximity_group: None,
            selected_proximity_interaction: None,
            analysis_method_card: None,
            chart_navigator_dragging: false,
            new_link_from: None,
            new_link_to: None,
            new_link_from_search: String::new(),
            new_link_to_search: String::new(),
            new_link_label: "ASSOCIATED WITH".into(),
            link_creation_armed: false,
            link_creation_from: None,
            new_entity_type_text: String::new(),
            new_link_type_text: String::new(),
            import_path: data_dir.join("sample_relationships.csv").to_string_lossy().into_owned(),
            import_into_new_chart: false,
            import_ingest_source_override: None,
            delimited_import_counts: None,
            import_headers: Vec::new(),
            import_preview: Vec::new(),
            import_record_count: 0,
            import_inspection_worker: None,
            import_inspection_cancel: None,
            import_inspection_progress: None,
            delimited_import_worker: None,
            delimited_import_cancel: None,
            delimited_import_progress: None,
            delimited_import_snapshot: None,
            pending_interchange_metadata: None,
            background_imports_enabled: true,
            interchange_import_worker: None,
            anx_import_worker: None,
            xslt_import_worker: None,
            xslt_stylesheet_path: String::new(),
            import_column_mapping: ImportColumnMapping::default(),
            import_spec_name: String::new(),
            import_design_package_path: String::new(),
            import_design_package_name: String::new(),
            import_design_replace_selected: false,
            selected_import_spec: None,
            remember_import_design_source: false,
            pending_import_design_source: None,
            show_import_wizard: false,
            export_path: data_dir.join("chart-export.csv").to_string_lossy().into_owned(),
            graphml_export_path: data_dir
                .join("chart-export.graphml")
                .to_string_lossy()
                .into_owned(),
            graphml_include_source_catalog: false,
            kml_export_path: data_dir
                .join("chart-export.kml")
                .to_string_lossy()
                .into_owned(),
            anx_export_path: data_dir
                .join("chart-export.anx")
                .to_string_lossy()
                .into_owned(),
            selected_link: None,
            show_all_relationship_labels: false,
            chart_link_overlap_point: None,
            chart_link_overlap_candidates: Vec::new(),
            chart_link_overlap_cycle: 0,
            page: WorkspacePage::Chart,
            entity_sort: EntitySort::Name,
            chart_entity_index_cache: None,
            chart_entity_index_worker: None,
            chart_entity_order_cache: None,
            chart_entity_order_snapshot: None,
            chart_entity_order_worker: None,
            chart_coordinate_cache: None,
            chart_entity_position_cache: None,
            chart_entity_position_worker: None,
            dense_entity_overview_worker: None,
            chart_relationship_type_cache: None,
            chart_relationship_type_build: None,
            chart_creation_options_build: None,
            path_entity_candidate_cache: None,
            most_connected_analysis_cache: None,
            most_connected_analysis_snapshot: None,
            most_connected_analysis_worker: None,
            most_connected_graph_revision: 0,
            timeline_domain_cache: None,
            timeline_event_cache: None,
            timeline_active_entity_cache: None,
            chart_creation_options_cache: None,
            theme_line_event_cache: None,
            focused_route_cache: None,
            connected_entity_counts_cache: None,
            linked_entity_panel_cache: None,
            selected_item_linked_records_cache: None,
            linked_entity_rows_progress: None,
            linked_entity_rows_worker: None,
            proximity_entity_names_cache: None,
            bridge_incident_records_cache: None,
            path_pair_records_cache: None,
            most_connected_measure: MostConnectedMeasure::default(),
            most_connected_relationship: None,
            linked_search_depth: 2,
            linked_search_follow_directions: false,
            layout_mode: LayoutMode::Connectivity,
            layout_iterations: 50,
            layout_worker: None,
            layout_restore: None,
            link_sort: LinkSort::Date,
            link_table_view: LinkTableView::Connections,
            connections_pair_filter: None,
            connections_table_cache: None,
            connections_table_worker: None,
            connections_table_snapshot: None,
            data_query: String::new(),
            data_source_filter: None,
            connections_for_selected: false,
            connections_within_timeline_range: false,
            path_start: None,
            path_end: None,
            path_entity_filter: String::new(),
            saved_path_name: String::new(),
            selection_set_name: String::new(),
            saved_path_package_path: data_dir.join("investigation-path.json").to_string_lossy().into_owned(),
            saved_path_import_name: String::new(),
            path_follow_directions: true,
            path_time_flow: PathTimeFlow::Any,
            path_use_timeline_range: true,
            path_timeline_range: None,
            path_result: Vec::new(),
            path_link_result: Vec::new(),
            path_analysis_worker: None,
            case_load_worker: None,
            case_load_cancellation: None,
            case_load_progress: None,
            case_path: case_path.clone(),
            case_path_input: case_path,
            show_case_open_dialog: false,
            case_open_directory: String::new(),
            case_open_entries: Vec::new(),
            case_open_directory_worker: None,
            case_open_directory_cancel: None,
            case_open_directory_loading: false,
            case_open_directory_error: None,
            case_open_entries_truncated: false,
            saved_case_fingerprint,
            case_dirty_hint: false,
            disk_case_json,
            case_disk_signature,
            case_disk_check_at: Instant::now(),
            external_case_update: false,
            external_scheduled_run_id: None,
            pending_external_run_review: None,
            pending_case_action: None,
            pending_case_action_scale_confirmation: false,
            pending_chart_delete: None,
            command_palette_open: false,
            command_palette_query: String::new(),
            command_palette_selection: 0,
            data_mode: DataMode::Relationships,
            merge_candidate: None,
            duplicate_candidates: Vec::new(),
            sql_path: data_dir.join("sample_connections.sqlite").to_string_lossy().into_owned(),
            sql_series: "Harbor Light connection review".into(),
            sql_query: "SELECT connection_id, source, source_type, target, target_type, relationship, event_date AS date, confidence, directed, source_reference, notes FROM connection_observations WHERE snapshot_id = :snapshot_id ORDER BY connection_id;".into(),
            sql_parameter_text: "snapshot_id=baseline".into(),
            sql_saved_search_id: None,
            sql_loaded_saved_search_id: None,
            sql_saved_search_name: String::new(),
            sql_saved_search_package_import_path: String::new(),
            sql_saved_search_package_export_path: String::new(),
            sql_saved_search_package_import_name: String::new(),
            sql_saved_search_package_import_database: String::new(),
            sql_saved_search_package_import_series: String::new(),
            sql_seed_parameter_name: "seed_entity_id".into(),
            sql_review_dynamic_seed_parameter_name: None,
            sql_seed_identity_key: String::new(),
            sql_seed_query_mode: false,
            sql_seed_page_offset: 0,
            sql_cleared_parameter_draft: None,
            sql_validation_preview: None,
            sql_skipped_endpoints: Vec::new(),
            sql_validation_preview_regressions_only: false,
            sql_schema_templates: Vec::new(),
            sql_schema_objects: Vec::new(),
            sql_schema_object_fingerprints: Vec::new(),
            sql_schema_filter: String::new(),
            sql_schema_template_index: 0,
            sql_schema_template_source: None,
            automation_repair_context: None,
            automation_job_filter: String::new(),
            automation_run_filter: String::new(),
            automation_run_trigger_filter: "all".into(),
            automation_run_note_drafts: HashMap::new(),
            automation_run_parameter_text: String::new(),
            automation_preflight_require_usable_connections: true,
            automation_preflight_require_unchanged_schema: false,
            automation_job_import_path: String::new(),
            automation_job_export_path: data_dir
                .join("automation-job.json")
                .to_string_lossy()
                .into_owned(),
            automation_job_import_name: String::new(),
            automation_job_import_chart: String::new(),
            automation_job_import_database_path: String::new(),
            automation_job_import_series: String::new(),
            automation_job_import_parameter_text: String::new(),
            automation_failed_runs_only: false,
            automation_schema_adaptation_only: false,
            automation_schema_stability_only: false,
            automation_runs_needing_review: false,
            automation_runs_with_unreviewed_regressions: false,
            sql_snapshot_source: None,
            sql_snapshot_index: None,
            sql_snapshot_filter: String::new(),
            sql_comparison_baseline_id: None,
            sql_delta_filter: SnapshotDeltaFilter::All,
            sql_delta_search: String::new(),
            sql_source_focus: None,
            automation_job_name: String::new(),
            automation_job_chart_id: initial_editor_chart_id,
            automation_query_timeout_minutes: SQL_QUERY_TIMEOUT_MINUTES,
            automation_minimum_connections: 0,
            automation_minimum_confidence: None,
            automation_maximum_connections: None,
            automation_maximum_regressions: None,
            automation_maximum_added_connections: None,
            automation_maximum_connection_property_changes: None,
            automation_maximum_entity_property_changes: None,
            automation_maximum_skipped_rows: None,
            automation_require_unchanged_schema: false,
            editing_automation_job: None,
            automation_duplicate_draft: None,
            automation_editor_before_edit: None,
            automation_worker: None,
            automation_progress: None,
            sql_plan_worker: None,
            sql_plan_result: None,
            sql_entity_source_worker: None,
            sql_entity_source_request: None,
            sql_entity_source_cancel: None,
            sql_entity_source_progress: None,
            sql_entity_source_result: None,
            sql_schema_worker: None,
            sql_schema_request: None,
            sql_lock_retry_count: 0,
            sql_query_timeout_minutes: SQL_QUERY_TIMEOUT_MINUTES,
            automation_schedule: "hourly".into(),
            automation_schedule_time: "00:00".into(),
            automation_schedule_weekday: 1,
            automation_schedule_month_day: 1,
            automation_schedule_require_usable_connections: true,
            automation_chart_export_dir: env::var("ARCH_NOTEBOOK_CHART_EXPORT_DIR")
                .unwrap_or_default(),
            automation_schedule_message: None,
            automation_schedule_target_path: None,
            automation_schedule_progress: None,
            automation_schedule_worker: None,
            automation_preflight_cancel: None,
            automation_cancel: Arc::new(AtomicBool::new(false)),
            close_after_automation: false,
        }
    }
}

// Keep first-run files out of the working directory so installed app launches behave consistently.
fn app_data_dir() -> PathBuf {
    if cfg!(target_os = "macos") {
        return env::var_os("HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("."))
            .join("Library/Application Support/Arch Notebook");
    }
    if cfg!(target_os = "windows") {
        return env::var_os("APPDATA")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("."))
            .join("Arch Notebook");
    }
    if let Some(xdg_data_home) = env::var_os("XDG_DATA_HOME").map(PathBuf::from) {
        if xdg_data_home.is_absolute() {
            return xdg_data_home.join("arch-notebook");
        }
    }
    env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."))
        .join(".local/share/arch-notebook")
}

fn analysis_pane_width_path(data_dir: &Path) -> PathBuf {
    data_dir.join("analysis-pane-width.txt")
}

fn load_analysis_pane_width(data_dir: &Path) -> f32 {
    fs::read_to_string(analysis_pane_width_path(data_dir))
        .ok()
        .and_then(|value| value.trim().parse::<f32>().ok())
        .filter(|value| value.is_finite())
        .unwrap_or(320.0)
        .clamp(240.0, 420.0)
}

fn save_analysis_pane_width(data_dir: &Path, width: f32) -> Result<(), String> {
    let width = width.clamp(240.0, 420.0);
    write_file_atomically(
        &analysis_pane_width_path(data_dir),
        format!("{width:.1}\n").as_bytes(),
    )
}

fn initialize_user_data(data_dir: &Path) -> std::io::Result<()> {
    fs::create_dir_all(data_dir)?;
    let samples: [(&str, &[u8]); 2] = [
        (
            "sample_connections.sqlite",
            include_bytes!("../archive/research.databases/sample_connections.sqlite"),
        ),
        (
            "sample_relationships.csv",
            include_bytes!("../archive/research.databases/sample_relationships.csv"),
        ),
    ];
    for (name, bytes) in samples {
        let path = data_dir.join(name);
        // Seed examples once; never replace analyst-edited files on a later launch.
        if !path.exists() {
            fs::write(path, bytes)?;
        }
    }
    Ok(())
}

fn demo_case() -> CaseFile {
    let e = |name: &str, kind: &str, detail: &str, x, y, color| Entity {
        id: Uuid::new_v4(),
        name: name.into(),
        kind: kind.into(),
        representation: EntityRepresentation::Icon,
        detail: detail.into(),
        attributes: Vec::new(),
        sql_attribute_values: Vec::new(),
        sql_attribute_baselines: Vec::new(),
        aliases: Vec::new(),
        external_ids: Vec::new(),
        merged_records: Vec::new(),
        x,
        y,
        position_locked: false,
        color,
    };
    let entities = vec![
        e(
            "Avery Rowan",
            "PERSON",
            "Known associate Â· DOB 1987-04-12",
            0.19,
            0.30,
            [55, 128, 162],
        ),
        e(
            "Cedarline Trading",
            "ORGANIZATION",
            "Regional supplier Â· Delaware",
            0.49,
            0.19,
            [126, 108, 180],
        ),
        e(
            "Harbor Point Depot",
            "LOCATION",
            "Last verified 2025-02-14",
            0.79,
            0.32,
            [69, 143, 118],
        ),
        e(
            "Phone 7",
            "PHONE",
            "+1 (617) 555-0197",
            0.29,
            0.69,
            [189, 130, 66],
        ),
        e(
            "Westline Transport LLC",
            "ORGANIZATION",
            "Registered 2024-08-03",
            0.61,
            0.72,
            [126, 108, 180],
        ),
    ];
    let id = |i: usize| entities[i].id;
    let links = vec![
        Link {
            from: id(0),
            to: id(1),
            label: "DIRECTOR OF".into(),
            date: "2025-01-06".into(),
            confidence: 3,
            directed: true,
            notes: "Corporate registry filing".into(),
            source_notes: String::new(),
            source_reference: "REG-1193 Â· Corporate registry".into(),
            connection_id: String::new(),
            ingest_source: None,
            attributes: Vec::new(),
        },
        Link {
            from: id(1),
            to: id(2),
            label: "LEASES".into(),
            date: "2025-01-28".into(),
            confidence: 2,
            directed: false,
            notes: "Property record".into(),
            source_notes: String::new(),
            source_reference: "LOC-81 Â· Property record".into(),
            connection_id: String::new(),
            ingest_source: None,
            attributes: Vec::new(),
        },
        Link {
            from: id(0),
            to: id(3),
            label: "USES NUMBER".into(),
            date: "2025-02-11".into(),
            confidence: 3,
            directed: false,
            notes: String::new(),
            source_notes: String::new(),
            source_reference: "SIG-14 Â· Communications report".into(),
            connection_id: String::new(),
            ingest_source: None,
            attributes: Vec::new(),
        },
        Link {
            from: id(3),
            to: id(4),
            label: "CONTACTED".into(),
            date: "2025-02-14".into(),
            confidence: 1,
            directed: true,
            notes: "Source report; uncorroborated".into(),
            source_notes: String::new(),
            source_reference: "HUM-203 Â· Uncorroborated report".into(),
            connection_id: String::new(),
            ingest_source: None,
            attributes: Vec::new(),
        },
        Link {
            from: id(4),
            to: id(2),
            label: "DELIVERS TO".into(),
            date: "2025-02-14".into(),
            confidence: 2,
            directed: true,
            notes: String::new(),
            source_notes: String::new(),
            source_reference: "LOG-77 Â· Delivery log".into(),
            connection_id: String::new(),
            ingest_source: None,
            attributes: Vec::new(),
        },
    ];
    CaseFile {
        format_version: CURRENT_CASE_FORMAT_VERSION,
        title: "HARBOR LIGHT // SAMPLE CASE".into(),
        description: "Fictional sample relationship investigation".into(),
        entities,
        links,
        labels: Vec::new(),
        active_chart_id: Uuid::new_v4(),
        active_chart_title: default_chart_title(),
        active_chart_zoom: default_chart_zoom(),
        active_chart_pan: [0.0, 0.0],
        chart_coordinate_bounds: None,
        chart_tabs: Vec::new(),
        chart_templates: Vec::new(),
        active_chart_template: None,
        snapshots: Vec::new(),
        automation_jobs: Vec::new(),
        automation_runs: Vec::new(),
        automation_batches: Vec::new(),
        import_specifications: Vec::new(),
        graphml_source_catalogs: Vec::new(),
        saved_paths: Vec::new(),
        selection_sets: Vec::new(),
        saved_sql_searches: Vec::new(),
    }
}

fn process_delimited_import(
    import_path: String,
    mapping: ImportColumnMapping,
    ingest_source_override: Option<String>,
    import_into_new_chart: bool,
    existing_entities: Vec<Entity>,
    existing_links: Vec<Link>,
    immutable_sources: HashSet<String>,
    cancel: &AtomicBool,
    progress: &AtomicUsize,
) -> (
    Result<(usize, usize, usize, Vec<Entity>, Vec<Link>, Option<String>), String>,
    Option<u64>,
) {
    let mut current_import_row: Option<u64> = None;
    let mut next_import_row = 2u64;
    let result =
        (|| -> Result<(usize, usize, usize, Vec<Entity>, Vec<Link>, Option<String>), String> {
            let delimiter = detect_import_delimiter(Path::new(&import_path))?;
            let mut reader = csv::ReaderBuilder::new()
                .delimiter(delimiter)
                .from_path(&import_path)
                .map_err(|e| e.to_string())?;
            let headers = reader
                .headers()
                .map_err(|e| e.to_string())?
                .iter()
                .map(str::to_owned)
                .collect::<Vec<_>>();
            let headers = normalize_delimited_headers(headers);
            validate_delimited_headers(headers.iter())?;
            let chart_title_column = headers
                .iter()
                .position(|header| header.eq_ignore_ascii_case("chart_title"));
            let mut imported_chart_title: Option<String> = None;
            let mut conflicting_chart_titles = false;
            let col = |field: &str, names: &[&str]| -> Result<Option<usize>, String> {
                let selected = match field {
                    "source" => &mapping.source,
                    "target" => &mapping.target,
                    "source_type" => &mapping.source_type,
                    "target_type" => &mapping.target_type,
                    "relationship" => &mapping.relationship,
                    "date" => &mapping.date,
                    "confidence" => &mapping.confidence,
                    "direction" => &mapping.direction,
                    "connection_id" => &mapping.connection_id,
                    "notes" => &mapping.notes,
                    "source_notes" => &mapping.source_notes,
                    "source_reference" => &mapping.source_reference,
                    "ingest_source" => &mapping.ingest_source,
                    "record_type" => &mapping.record_type,
                    "source_entity_id" => &mapping.source_entity_id,
                    "target_entity_id" => &mapping.target_entity_id,
                    "source_external_ids" => &mapping.source_external_ids,
                    "target_external_ids" => &mapping.target_external_ids,
                    "source_detail" => &mapping.source_detail,
                    "target_detail" => &mapping.target_detail,
                    "source_aliases" => &mapping.source_aliases,
                    "target_aliases" => &mapping.target_aliases,
                    "source_merged_records" => &mapping.source_merged_records,
                    "target_merged_records" => &mapping.target_merged_records,
                    "source_representation" => &mapping.source_representation,
                    "target_representation" => &mapping.target_representation,
                    "source_color" => &mapping.source_color,
                    "target_color" => &mapping.target_color,
                    "source_x" => &mapping.source_x,
                    "source_y" => &mapping.source_y,
                    "target_x" => &mapping.target_x,
                    "target_y" => &mapping.target_y,
                    "source_position_locked" => &mapping.source_position_locked,
                    "target_position_locked" => &mapping.target_position_locked,
                    _ => unreachable!("unknown import mapping field"),
                };
                if !selected.is_empty() {
                    Ok(headers
                        .iter()
                        .position(|header| header.trim().eq_ignore_ascii_case(selected.trim())))
                } else {
                    let matches = headers
                        .iter()
                        .enumerate()
                        .filter_map(|(index, header)| {
                            names
                                .iter()
                                .any(|name| header.trim().eq_ignore_ascii_case(name))
                                .then_some(index)
                        })
                        .collect::<Vec<_>>();
                    if matches.len() > 1 {
                        return Err(format!(
                            "CSV has ambiguous {field} columns: {}",
                            matches
                                .iter()
                                .map(|index| headers[*index].trim())
                                .collect::<Vec<_>>()
                                .join(", ")
                        ));
                    }
                    Ok(matches.first().copied())
                }
            };
            let record_type = col("record_type", &["record_type"])?;
            let source_entity_id = col("source_entity_id", &["source_entity_id"])?;
            let target_entity_id = col("target_entity_id", &["target_entity_id"])?;
            let source_external_ids = col("source_external_ids", &["source_external_ids_json"])?;
            let target_external_ids = col("target_external_ids", &["target_external_ids_json"])?;
            let source = col("source", &["source", "from", "entity_a"])?
                .ok_or("CSV needs a source column")?;
            let target = col("target", &["target", "to", "entity_b"])?;
            if target.is_none() && record_type.is_none() {
                return Err("CSV needs a target column unless it contains record_type".into());
            }
            let rel = col("relationship", &["relationship", "link", "type"])?;
            let date = col("date", &["date", "datetime"])?;
            let confidence = col("confidence", &["confidence"])?;
            let source_type = col(
                "source_type",
                &["source_type", "from_type", "entity_a_type"],
            )?;
            let target_type = col("target_type", &["target_type", "to_type", "entity_b_type"])?;
            let source_detail = col("source_detail", &["source_detail_json"])?;
            let target_detail = col("target_detail", &["target_detail_json"])?;
            let source_aliases = col("source_aliases", &["source_aliases_json"])?;
            let target_aliases = col("target_aliases", &["target_aliases_json"])?;
            let source_merged_records =
                col("source_merged_records", &["source_merged_records_json"])?;
            let target_merged_records =
                col("target_merged_records", &["target_merged_records_json"])?;
            let source_representation = col("source_representation", &["source_representation"])?;
            let target_representation = col("target_representation", &["target_representation"])?;
            let source_color = col("source_color", &["source_color"])?;
            let target_color = col("target_color", &["target_color"])?;
            let source_x = col("source_x", &["source_x"])?;
            let source_y = col("source_y", &["source_y"])?;
            let target_x = col("target_x", &["target_x"])?;
            let target_y = col("target_y", &["target_y"])?;
            let source_position_locked =
                col("source_position_locked", &["source_position_locked"])?;
            let target_position_locked =
                col("target_position_locked", &["target_position_locked"])?;
            let direction = col("direction", &["directed", "direction"])?;
            let notes = col("notes", &["notes", "description"])?;
            let source_notes = col("source_notes", &["source_notes"])?;
            let source_reference = col(
                "source_reference",
                &["source_reference", "evidence", "reference", "source_id"],
            )?;
            let connection_id = col(
                "connection_id",
                &[
                    "connection_id",
                    "link_id",
                    "relationship_id",
                    "record_id",
                    "id",
                ],
            )?;
            let ingest_source = col("ingest_source", &["ingest_source"])?;
            let mut attribute_columns: Vec<(bool, String, usize)> = headers
                .iter()
                .enumerate()
                .filter_map(|(index, header)| {
                    let lower = header.to_ascii_lowercase();
                    [("source_attribute:", true), ("target_attribute:", false)]
                        .into_iter()
                        .find_map(|(prefix, is_source)| {
                            lower
                                .strip_prefix(prefix)
                                .filter(|name| !name.trim().is_empty())
                                .map(|_| {
                                    (is_source, header[prefix.len()..].trim().to_string(), index)
                                })
                        })
                })
                .collect();
            let mut connection_attribute_columns = Vec::new();
            for (index, header) in headers.iter().enumerate() {
                let header = header.trim();
                let Some(prefix) = header.get(..21) else {
                    continue;
                };
                if !prefix.eq_ignore_ascii_case("connection_attribute:") {
                    continue;
                }
                let name = header.get(21..).unwrap_or_default().trim();
                if name.is_empty() {
                    return Err("CSV connection_attribute column needs a property name".into());
                }
                connection_attribute_columns.push((name.to_owned(), index));
            }
            connection_attribute_columns.sort_by(|left, right| {
                left.0
                    .to_ascii_lowercase()
                    .cmp(&right.0.to_ascii_lowercase())
            });
            for pair in connection_attribute_columns.windows(2) {
                if pair[0].0.eq_ignore_ascii_case(&pair[1].0) {
                    return Err(format!(
                        "CSV has duplicate connection attribute: {}",
                        pair[0].0
                    ));
                }
            }
            for attribute in &mapping.connection_attributes {
                if attribute.column.is_empty() && attribute.key.trim().is_empty() {
                    continue;
                }
                if attribute.column.is_empty() || attribute.key.trim().is_empty() {
                    return Err(
                        "mapped connection properties need both a source column and a property name"
                            .into(),
                    );
                }
                let index = headers
                    .iter()
                    .position(|header| header.eq_ignore_ascii_case(&attribute.column))
                    .ok_or_else(|| {
                        format!(
                            "mapped connection property column is missing: {}",
                            attribute.column
                        )
                    })?;
                let name = attribute.key.trim();
                if connection_attribute_columns
                    .iter()
                    .any(|(existing, _)| existing.eq_ignore_ascii_case(name))
                {
                    return Err(format!(
                        "connection property is mapped more than once: {name}"
                    ));
                }
                connection_attribute_columns.push((name.to_owned(), index));
            }
            connection_attribute_columns.sort_by(|left, right| {
                left.0
                    .to_ascii_lowercase()
                    .cmp(&right.0.to_ascii_lowercase())
            });
            for attribute in &mapping.entity_attributes {
                if attribute.column.is_empty() && attribute.key.trim().is_empty() {
                    continue;
                }
                if attribute.column.is_empty() || attribute.key.trim().is_empty() {
                    return Err(
                        "mapped entity attributes need both a source column and a property name"
                            .into(),
                    );
                }
                let index = headers
                    .iter()
                    .position(|header| header.eq_ignore_ascii_case(&attribute.column))
                    .ok_or_else(|| {
                        format!(
                            "mapped entity attribute column is missing: {}",
                            attribute.column
                        )
                    })?;
                if attribute_columns.iter().any(|(source_side, key, _)| {
                    *source_side == attribute.source
                        && key.eq_ignore_ascii_case(attribute.key.trim())
                }) {
                    return Err(format!(
                        "entity attribute is mapped more than once: {}",
                        attribute.key.trim()
                    ));
                }
                attribute_columns.push((attribute.source, attribute.key.trim().to_owned(), index));
            }
            let mut row_filters = Vec::new();
            for filter in &mapping.row_filters {
                if filter.column.is_empty() && filter.value.is_empty() {
                    continue;
                }
                if filter.column.is_empty() {
                    return Err("row filters need a column".into());
                }
                let index = headers
                    .iter()
                    .position(|header| header.eq_ignore_ascii_case(&filter.column))
                    .ok_or_else(|| format!("row filter column is missing: {}", filter.column))?;
                row_filters.push((index, filter.operator, filter.value.clone()));
            }
            let value_transforms = compile_import_value_transforms(
                headers.iter().map(String::as_str),
                &mapping.value_transforms,
            )?;
            let mut created = 0;
            let mut updated = 0;
            let mut skipped = 0;
            let mut imported_ids: HashMap<(Option<String>, String), u64> = HashMap::new();
            let mut imported_natural_keys: HashMap<(Option<String>, String), u64> = HashMap::new();
            let mut imported_entity_values: HashMap<(Uuid, String), (String, u64)> = HashMap::new();
            let mut imported_external_ids: HashMap<Uuid, HashMap<String, String>> = HashMap::new();
            let mut imported_external_id_rows: HashMap<(Uuid, String), u64> = HashMap::new();
            let mut entities = if import_into_new_chart {
                Vec::new()
            } else {
                existing_entities
            };
            let mut entity_index = EntityIndex::new(&entities);
            let mut links = if import_into_new_chart {
                Vec::new()
            } else {
                existing_links
            };
            let mut links_by_id: HashMap<(Option<String>, String), Vec<usize>> = HashMap::new();
            let mut links_by_natural_key: HashMap<(String, String), Vec<usize>> = HashMap::new();
            for (index, link) in links.iter().enumerate() {
                if !link.connection_id.is_empty() {
                    links_by_id
                        .entry((link.ingest_source.clone(), link.connection_id.clone()))
                        .or_default()
                        .push(index);
                } else if let Some(ingest_source) = &link.ingest_source {
                    links_by_natural_key
                        .entry(indexed_link_natural_key(
                            ingest_source,
                            link.from,
                            link.to,
                            &link.label,
                            link.directed,
                        ))
                        .or_default()
                        .push(index);
                }
            }
            for record in reader.records() {
                if cancel.load(Ordering::Relaxed) {
                    return Err("import cancelled by analyst".into());
                }
                if next_import_row % 1_000 == 0 {
                    progress.store(next_import_row as usize, Ordering::Relaxed);
                }
                let row = match record {
                    Ok(row) => row,
                    Err(error) => {
                        let line = error
                            .position()
                            .map(|position| position.line())
                            .unwrap_or(next_import_row);
                        current_import_row = Some(line);
                        return Err(error.to_string());
                    }
                };
                current_import_row = Some(
                    row.position()
                        .map(|position| position.line())
                        .unwrap_or(next_import_row),
                );
                next_import_row = current_import_row.unwrap_or(next_import_row) + 1;
                let mut values: Vec<String> = row
                    .iter()
                    .map(|value| {
                        if mapping.trim_whitespace {
                            value.trim().to_owned()
                        } else {
                            value.to_owned()
                        }
                    })
                    .collect();
                apply_import_value_transforms(&mut values, &value_transforms)?;
                let row = csv::StringRecord::from(values);
                let included = row_filters.iter().all(|(index, operator, expected)| {
                    import_filter_matches(row.get(*index).unwrap_or(""), *operator, expected)
                });
                if !included {
                    skipped += 1;
                    continue;
                }
                if let Some(index) = chart_title_column
                    && let Some(title) = row
                        .get(index)
                        .map(str::trim)
                        .filter(|title| !title.is_empty())
                {
                    if imported_chart_title
                        .as_ref()
                        .is_some_and(|existing| existing != title)
                    {
                        conflicting_chart_titles = true;
                    } else {
                        imported_chart_title.get_or_insert_with(|| title.to_owned());
                    }
                }
                let row_type = record_type
                    .and_then(|index| row.get(index))
                    .unwrap_or("connection")
                    .trim();
                let entity_only = row_type.eq_ignore_ascii_case("entity");
                if !entity_only
                    && !row_type.is_empty()
                    && !row_type.eq_ignore_ascii_case("connection")
                {
                    return Err(format!("CSV record_type is unsupported: {row_type}"));
                }
                let source_name = row.get(source).unwrap_or("");
                let target_name = target.and_then(|index| row.get(index)).unwrap_or("");
                let source_name = if mapping.trim_whitespace {
                    source_name.trim()
                } else {
                    source_name
                };
                let target_name = if mapping.trim_whitespace {
                    target_name.trim()
                } else {
                    target_name
                };
                if source_name.trim().is_empty() || (!entity_only && target_name.trim().is_empty())
                {
                    skipped += 1;
                    continue;
                }
                let external_id = connection_id
                    .and_then(|i| row.get(i))
                    .unwrap_or("")
                    .trim()
                    .to_owned();
                let ingest_source = ingest_source
                    .and_then(|i| row.get(i))
                    .map(str::trim)
                    .filter(|source| !source.is_empty())
                    .map(str::to_owned)
                    .or_else(|| ingest_source_override.clone());
                if !external_id.is_empty() {
                    let key = (ingest_source.clone(), external_id.clone());
                    if let Some(first_row) = imported_ids.get(&key) {
                        return Err(format!(
                            "CSV rows {first_row} and {} contain duplicate connection_id: {external_id}",
                            current_import_row.unwrap_or_default()
                        ));
                    }
                    imported_ids.insert(key, current_import_row.unwrap_or_default());
                }
                let source_type_value = source_type.and_then(|i| row.get(i)).unwrap_or("").trim();
                let target_type_value = target_type.and_then(|i| row.get(i)).unwrap_or("").trim();
                let parse_entity_id =
                    |column: Option<usize>, side: &str| -> Result<Option<Uuid>, String> {
                        column
                            .and_then(|index| row.get(index))
                            .map(str::trim)
                            .filter(|value| !value.is_empty())
                            .map(|value| {
                                Uuid::parse_str(value).map_err(|error| {
                                    format!("CSV {side}_entity_id is invalid: {error}")
                                })
                            })
                            .transpose()
                    };
                let source_id = parse_entity_id(source_entity_id, "source")?;
                let target_id = if entity_only {
                    source_id
                } else {
                    parse_entity_id(target_entity_id, "target")?
                };
                let entity_count_before_row = entities.len();
                let a = entity_index.find_or_add_entity_with_id(
                    source_name,
                    source_type_value,
                    source_id,
                    &mut entities,
                )?;
                // Entity-only imports (such as approved document handoffs) do
                // not produce relationship rows. Include their record counts
                // in the import summary so a successful import is not reported
                // as "0 NEW" while hundreds of entities were added.
                if entity_only {
                    if entities.len() > entity_count_before_row {
                        created += 1;
                    } else {
                        updated += 1;
                    }
                }
                let b = if entity_only {
                    a
                } else {
                    entity_index.find_or_add_entity_with_id(
                        target_name,
                        target_type_value,
                        target_id,
                        &mut entities,
                    )?
                };
                for (entity_id, is_source) in [(a, true), (b, false)] {
                    let entity_position = entity_index.by_id[&entity_id];
                    let entity_name = entities[entity_position].name.clone();
                    let external_ids_column = if is_source {
                        source_external_ids
                    } else {
                        target_external_ids
                    };
                    if let Some(index) = external_ids_column {
                        let encoded = row.get(index).unwrap_or("");
                        if !encoded.is_empty() {
                            let external_ids = serde_json::from_str::<Vec<(String, String)>>(encoded)
                                .map_err(|error| format!("CSV has invalid {}_external_ids_json for {entity_name}: {error}", if is_source { "source" } else { "target" }))?;
                            let mut normalized = Vec::new();
                            for (source, external_id) in external_ids {
                                let source = source.trim().to_owned();
                                let external_id = external_id.trim().to_owned();
                                if source.is_empty() || external_id.is_empty() {
                                    return Err(format!(
                                        "CSV has an empty {} external identity for {entity_name}",
                                        if is_source { "source" } else { "target" }
                                    ));
                                }
                                if !normalized.contains(&(source.clone(), external_id.clone())) {
                                    normalized.push((source, external_id));
                                }
                            }
                            let imported_by_source =
                                imported_external_ids.entry(entity_id).or_default();
                            for (source, external_id) in normalized {
                                if let Some(previous) = imported_by_source.get(&source)
                                    && previous != &external_id
                                {
                                    let first_row = imported_external_id_rows
                                        .get(&(entity_id, source.clone()))
                                        .copied()
                                        .unwrap_or_default();
                                    return Err(format!(
                                        "CSV rows {first_row} and {} have conflicting external identities for {entity_name} Â· {source}: {previous} / {external_id}",
                                        current_import_row.unwrap_or_default()
                                    ));
                                }
                                if !imported_by_source.contains_key(&source) {
                                    imported_external_id_rows.insert(
                                        (entity_id, source.clone()),
                                        current_import_row.unwrap_or_default(),
                                    );
                                    imported_by_source.insert(source, external_id);
                                }
                            }
                            let mut merged: Vec<(String, String)> = entities[entity_position]
                                .external_ids
                                .iter()
                                .filter(|(source, _)| !imported_by_source.contains_key(source))
                                .cloned()
                                .collect();
                            merged.extend(imported_by_source.iter().map(
                                |(source, external_id)| (source.clone(), external_id.clone()),
                            ));
                            merged.sort();
                            entities[entity_position].external_ids = merged;
                        }
                    }
                    let color_column = if is_source {
                        source_color
                    } else {
                        target_color
                    };
                    if let Some(index) = color_column {
                        let value = row.get(index).unwrap_or("").trim();
                        if !value.is_empty() {
                            let color = parse_entity_color(value).map_err(|error| {
                                format!(
                                    "CSV has invalid {}_color for {entity_name}: {error}",
                                    if is_source { "source" } else { "target" }
                                )
                            })?;
                            let canonical_color =
                                format!("#{:02X}{:02X}{:02X}", color[0], color[1], color[2]);
                            record_imported_entity_value(
                                &mut imported_entity_values,
                                entity_id,
                                "color",
                                &canonical_color,
                                &entity_name,
                                current_import_row.unwrap_or_default(),
                            )?;
                            entities[entity_position].color = color;
                        }
                    }
                    let representation_column = if is_source {
                        source_representation
                    } else {
                        target_representation
                    };
                    if let Some(index) = representation_column {
                        let value = row.get(index).unwrap_or("").trim();
                        if !value.is_empty() {
                            let representation = EntityRepresentation::parse(value).ok_or_else(|| {
                                format!(
                                    "CSV has unsupported {}_representation for {entity_name}: {value}",
                                    if is_source { "source" } else { "target" }
                                )
                            })?;
                            record_imported_entity_value(
                                &mut imported_entity_values,
                                entity_id,
                                "representation",
                                representation.label(),
                                &entity_name,
                                current_import_row.unwrap_or_default(),
                            )?;
                            entities[entity_position].representation = representation;
                        }
                    }
                    for (column, key) in [
                        (if is_source { source_x } else { target_x }, "x"),
                        (if is_source { source_y } else { target_y }, "y"),
                    ] {
                        if let Some(index) = column {
                            let value = row.get(index).unwrap_or("").trim();
                            if !value.is_empty() {
                                let position = parse_entity_position(value).map_err(|error| {
                                    format!(
                                        "CSV has invalid {}_{key} for {entity_name}: {error}",
                                        if is_source { "source" } else { "target" }
                                    )
                                })?;
                                let canonical_position = position.to_string();
                                record_imported_entity_value(
                                    &mut imported_entity_values,
                                    entity_id,
                                    key,
                                    &canonical_position,
                                    &entity_name,
                                    current_import_row.unwrap_or_default(),
                                )?;
                                match key {
                                    "x" => entities[entity_position].x = position,
                                    _ => entities[entity_position].y = position,
                                }
                            }
                        }
                    }
                    let lock_column = if is_source {
                        source_position_locked
                    } else {
                        target_position_locked
                    };
                    if let Some(index) = lock_column {
                        let value = row.get(index).unwrap_or("").trim();
                        if !value.is_empty() {
                            let locked = parse_import_bool(value).map_err(|error| {
                                format!(
                                    "CSV has invalid {}_position_locked for {entity_name}: {error}",
                                    if is_source { "source" } else { "target" }
                                )
                            })?;
                            record_imported_entity_value(
                                &mut imported_entity_values,
                                entity_id,
                                "position_locked",
                                if locked { "true" } else { "false" },
                                &entity_name,
                                current_import_row.unwrap_or_default(),
                            )?;
                            entities[entity_position].position_locked = locked;
                        }
                    }
                    let detail_column = if is_source {
                        source_detail
                    } else {
                        target_detail
                    };
                    if let Some(index) = detail_column {
                        let encoded = row.get(index).unwrap_or("");
                        if !encoded.is_empty() {
                            let detail =
                                serde_json::from_str::<String>(encoded).map_err(|error| {
                                    format!(
                                        "CSV has invalid {}_detail_json for {entity_name}: {error}",
                                        if is_source { "source" } else { "target" }
                                    )
                                })?;
                            record_imported_entity_value(
                                &mut imported_entity_values,
                                entity_id,
                                "detail",
                                &detail,
                                &entity_name,
                                current_import_row.unwrap_or_default(),
                            )?;
                            entities[entity_position].detail = detail;
                        }
                    }
                    let aliases_column = if is_source {
                        source_aliases
                    } else {
                        target_aliases
                    };
                    if let Some(index) = aliases_column {
                        let encoded = row.get(index).unwrap_or("");
                        if !encoded.is_empty() {
                            let aliases = serde_json::from_str::<Vec<String>>(encoded).map_err(|error| {
                                format!("CSV has invalid {}_aliases_json for {entity_name}: {error}", if is_source {"source"} else {"target"})
                            })?;
                            let canonical_aliases = serde_json::to_string(&aliases)
                                .map_err(|error| error.to_string())?;
                            record_imported_entity_value(
                                &mut imported_entity_values,
                                entity_id,
                                "aliases",
                                &canonical_aliases,
                                &entity_name,
                                current_import_row.unwrap_or_default(),
                            )?;
                            entities[entity_position].aliases = aliases;
                            entity_index.refresh_aliases(entity_id, &entities);
                        }
                    }
                    let merged_records_column = if is_source {
                        source_merged_records
                    } else {
                        target_merged_records
                    };
                    if let Some(index) = merged_records_column {
                        let encoded = row.get(index).unwrap_or("").trim();
                        if !encoded.is_empty() {
                            let merged_records = serde_json::from_str::<Vec<MergedEntityRecord>>(
                                encoded,
                            )
                            .map_err(|error| {
                                format!(
                                    "CSV has invalid {}_merged_records_json for {entity_name}: {error}",
                                    if is_source { "source" } else { "target" }
                                )
                            })?;
                            let canonical = serde_json::to_string(&merged_records)
                                .map_err(|error| error.to_string())?;
                            record_imported_merged_records(
                                &mut imported_entity_values,
                                entity_id,
                                &canonical,
                                &entity_name,
                                current_import_row.unwrap_or_default(),
                            )?;
                            entities[entity_position].merged_records = merged_records;
                        }
                    }
                    for (attribute_is_source, name, index) in &attribute_columns {
                        if *attribute_is_source != is_source {
                            continue;
                        }
                        let value = row.get(*index).unwrap_or("").trim();
                        if value.is_empty() {
                            continue;
                        }
                        record_imported_entity_value(
                            &mut imported_entity_values,
                            entity_id,
                            &format!("attribute:{name}"),
                            value,
                            &entity_name,
                            current_import_row.unwrap_or_default(),
                        )?;
                        let entity = &mut entities[entity_position];
                        set_entity_base_attribute(entity, name, value);
                    }
                }
                if entity_only {
                    continue;
                }
                let confidence_value = confidence.and_then(|i| row.get(i)).unwrap_or("").trim();
                let confidence = if confidence_value.is_empty() {
                    2
                } else {
                    confidence_value
                        .parse::<u8>()
                        .ok()
                        .filter(|value| (1..=3).contains(value))
                        .ok_or_else(|| {
                            format!(
                                "CSV confidence must be an integer from 1 to 3, got: {confidence_value}"
                            )
                        })?
                };
                let direction_value = direction
                    .and_then(|i| row.get(i))
                    .unwrap_or("")
                    .trim()
                    .to_ascii_lowercase();
                let directed = match direction_value.as_str() {
                    "" | "true" | "1" | "yes" | "directed" | "â†’" => true,
                    "false" | "0" | "no" | "undirected" | "â†”" => false,
                    value => return Err(format!("CSV direction has unsupported value: {value}")),
                };
                let relationship = rel
                    .and_then(|i| row.get(i))
                    .filter(|value| !value.is_empty())
                    .unwrap_or("ASSOCIATED WITH");
                let natural_key = connection_refresh_key("", a, b, relationship, directed);
                if external_id.is_empty() && ingest_source.is_some() {
                    let key = (ingest_source.clone(), natural_key.clone());
                    if let Some(first_row) = imported_natural_keys.get(&key) {
                        return Err(format!(
                            "CSV rows {first_row} and {} contain an ambiguous duplicate connection without connection_id: {} â€” {} â€” {}",
                            current_import_row.unwrap_or_default(),
                            source_name,
                            relationship,
                            target_name
                        ));
                    }
                    imported_natural_keys.insert(key, current_import_row.unwrap_or_default());
                }
                let mut imported = Link {
                    from: a,
                    to: b,
                    connection_id: external_id.clone(),
                    label: relationship.into(),
                    date: date.and_then(|i| row.get(i)).unwrap_or("").into(),
                    confidence,
                    directed,
                    notes: notes.and_then(|i| row.get(i)).unwrap_or("").into(),
                    source_notes: source_notes.and_then(|i| row.get(i)).unwrap_or("").into(),
                    source_reference: source_reference
                        .and_then(|i| row.get(i))
                        .unwrap_or("")
                        .into(),
                    ingest_source: ingest_source.clone(),
                    attributes: Vec::new(),
                };
                let existing: Vec<usize> = if !external_id.is_empty() {
                    links_by_id
                        .get(&(ingest_source.clone(), external_id.clone()))
                        .cloned()
                        .unwrap_or_default()
                } else if let Some(source_key) = &ingest_source {
                    links_by_natural_key
                        .get(&indexed_link_natural_key(
                            source_key,
                            a,
                            b,
                            relationship,
                            directed,
                        ))
                        .into_iter()
                        .flatten()
                        .copied()
                        .collect()
                } else {
                    Vec::new()
                };
                if let [index] = existing.as_slice() {
                    imported.attributes = links[*index].attributes.clone();
                }
                for (name, column_index) in &connection_attribute_columns {
                    let value = row.get(*column_index).unwrap_or("").trim();
                    if value.is_empty() {
                        continue;
                    }
                    if let Some((_, existing_value)) = imported
                        .attributes
                        .iter_mut()
                        .find(|(existing_name, _)| existing_name.eq_ignore_ascii_case(name))
                    {
                        *existing_value = value.to_owned();
                    } else {
                        imported.attributes.push((name.clone(), value.to_owned()));
                    }
                }
                imported.attributes.sort_by(|left, right| {
                    left.0
                        .to_ascii_lowercase()
                        .cmp(&right.0.to_ascii_lowercase())
                });
                validate_connection_attributes(&imported.attributes)
                    .map_err(|error| format!("CSV connection properties are invalid: {error}"))?;
                if source_notes.is_none()
                    && let [index] = existing.as_slice()
                {
                    imported.source_notes = links[*index].source_notes.clone();
                }
                if ingest_source
                    .as_ref()
                    .is_some_and(|source| immutable_sources.contains(source))
                {
                    match existing.as_slice() {
                        [index] if !same_sql_connection(&links[*index], &imported) => {
                            return Err(format!(
                                "CSV cannot modify SQL-owned connection from {external_id_or_key}; ingest the change from SQLite",
                                external_id_or_key = if external_id.is_empty() {
                                    format!(
                                        "natural key {} â€” {} â€” {}",
                                        source_name, relationship, target_name
                                    )
                                } else {
                                    format!("connection_id {external_id}")
                                }
                            ));
                        }
                        [] => {
                            return Err(format!(
                                "CSV contains a new SQL-owned connection from {source}; ingest it from SQLite"
                            ));
                        }
                        _ => {}
                    }
                }
                match existing.as_slice() {
                    [index] => {
                        links[*index] = imported;
                        index_imported_link(
                            &mut links_by_id,
                            &mut links_by_natural_key,
                            *index,
                            &links[*index],
                        );
                        updated += 1;
                    }
                    [] => {
                        links.push(imported);
                        let index = links.len() - 1;
                        index_imported_link(
                            &mut links_by_id,
                            &mut links_by_natural_key,
                            index,
                            &links[index],
                        );
                        created += 1;
                    }
                    _ => {
                        return Err(if external_id.is_empty() {
                            format!(
                                "case contains multiple provenance-matched natural-key connections: {} â€” {} â€” {}",
                                source_name, relationship, target_name
                            )
                        } else {
                            format!(
                                "case contains multiple connections with connection_id: {external_id}"
                            )
                        });
                    }
                }
            }
            current_import_row = None;
            let mut imported_entity_identities = HashMap::<(String, String), Uuid>::new();
            for entity in &entities {
                for identity in &entity.external_ids {
                    if let Some(previous) =
                        imported_entity_identities.insert(identity.clone(), entity.id)
                        && previous != entity.id
                    {
                        return Err(format!(
                            "CSV assigns source entity identity {} to multiple chart entities",
                            identity.1
                        ));
                    }
                }
            }
            Ok((
                created,
                updated,
                skipped,
                entities,
                links,
                (!conflicting_chart_titles)
                    .then_some(imported_chart_title)
                    .flatten(),
            ))
        })();
    (result, current_import_row)
}

impl App {
    fn cached_path_entity_candidates(&mut self) -> (Arc<Vec<(Uuid, String)>>, usize, bool) {
        let chart_id = self.case.active_chart_id;
        let graph_revision = self.most_connected_graph_revision;
        let query = self.path_entity_filter.trim().to_owned();
        if let Some(cache) = self.path_entity_candidate_cache.as_ref()
            && (cache.chart_id, cache.graph_revision, cache.query.as_str())
                == (chart_id, graph_revision, query.as_str())
        {
            return (
                Arc::clone(&cache.candidates),
                cache.total_matches,
                cache.truncated,
            );
        }

        let started = Instant::now();
        let mut candidates = Vec::new();
        let mut total_matches = 0;
        let dense_chart = self.case.entities.len() > DENSE_CHART_ENTITY_ORDER_WORKER_THRESHOLD;
        let candidate_limit = if dense_chart {
            DENSE_CHART_PATH_ENTITY_CANDIDATE_LIMIT
        } else {
            usize::MAX
        };
        let truncated = if query.is_empty() && dense_chart {
            total_matches = self.case.entities.len();
            candidates.extend(
                self.case
                    .entities
                    .iter()
                    .take(DENSE_CHART_PATH_ENTITY_EMPTY_QUERY_LIMIT)
                    .map(|entity| (entity.id, format!("{} Â· {}", entity.name, entity.kind))),
            );
            candidates.len() < total_matches
        } else {
            let terms = chart_search_terms(&query);
            for entity in &self.case.entities {
                if !chart_search_text_matches(&entity_search_text(entity).to_lowercase(), &terms) {
                    continue;
                }
                total_matches += 1;
                if candidates.len() < candidate_limit {
                    candidates.push((entity.id, format!("{} Â· {}", entity.name, entity.kind)));
                }
            }
            total_matches > candidate_limit
        };
        record_chart_diagnostic(
            "chart_path_endpoint_options_build",
            started.elapsed(),
            self.case.entities.len(),
            self.case.links.len(),
            candidates.len(),
        );
        let candidates = Arc::new(candidates);
        self.path_entity_candidate_cache = Some(PathEntityCandidateCache {
            chart_id,
            graph_revision,
            query,
            candidates: Arc::clone(&candidates),
            total_matches,
            truncated,
        });
        (candidates, total_matches, truncated)
    }

    fn cached_chart_entity_indices(&mut self) -> Arc<HashMap<Uuid, usize>> {
        let key = (
            self.case.active_chart_id,
            self.most_connected_graph_revision,
        );
        if let Some((chart_id, revision, indices)) = &self.chart_entity_index_cache
            && (*chart_id, *revision) == key
        {
            return Arc::clone(indices);
        }
        let started = Instant::now();
        let indices = Arc::new(chart_entity_indices(&self.case));
        record_chart_diagnostic(
            "chart_entity_index_cache_build",
            started.elapsed(),
            self.case.entities.len(),
            self.case.links.len(),
            self.case.labels.len(),
        );
        self.chart_entity_index_cache = Some((key.0, key.1, Arc::clone(&indices)));
        indices
    }

    fn chart_entity_indices_for_analysis(
        &mut self,
        ctx: &egui::Context,
    ) -> (Arc<HashMap<Uuid, usize>>, bool) {
        let key = (
            self.case.active_chart_id,
            self.most_connected_graph_revision,
        );
        if let Some((chart_id, revision, indices)) = &self.chart_entity_index_cache
            && (*chart_id, *revision) == key
        {
            self.chart_entity_index_worker = None;
            return (Arc::clone(indices), false);
        }

        let current_dense_position_worker =
            self.chart_entity_position_worker
                .as_ref()
                .is_some_and(|worker| {
                    worker.key.chart_id == key.0 && worker.key.graph_revision == key.1
                });
        if self.case.entities.len() > DENSE_CHART_ENTITY_LIMIT && current_dense_position_worker {
            // The dense position worker already builds this index. Let it finish rather than
            // rebuilding the same 100k-entry map on the UI thread for the analysis pane.
            ctx.request_repaint_after(Duration::from_millis(16));
            return (Arc::new(HashMap::new()), true);
        }

        let worker_key = ChartEntityIndexWorkerKey {
            chart_id: key.0,
            graph_revision: key.1,
        };
        if let Some(worker) = self.chart_entity_index_worker.as_ref()
            && worker.key == worker_key
        {
            match worker.receiver.try_recv() {
                Ok(result) => {
                    self.chart_entity_index_worker = None;
                    if result.key == worker_key {
                        let indices = Arc::new(result.indices);
                        self.chart_entity_index_cache = Some((
                            worker_key.chart_id,
                            worker_key.graph_revision,
                            Arc::clone(&indices),
                        ));
                        return (indices, false);
                    }
                }
                Err(mpsc::TryRecvError::Empty) => {
                    ctx.request_repaint_after(Duration::from_millis(16));
                    return (Arc::new(HashMap::new()), true);
                }
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.chart_entity_index_worker = None;
                }
            }
        } else if self.chart_entity_index_worker.is_some() {
            self.chart_entity_index_worker = None;
        }

        let entity_ids = self
            .case
            .entities
            .iter()
            .map(|entity| entity.id)
            .collect::<Vec<_>>();
        let (sender, receiver) = mpsc::channel();
        let result_key = worker_key.clone();
        let worker_started = std::thread::Builder::new()
            .name("chart-entity-index".into())
            .spawn(move || {
                let mut indices = HashMap::with_capacity(entity_ids.len());
                for (index, entity_id) in entity_ids.into_iter().enumerate() {
                    if index > 0 && index % 4_096 == 0 {
                        thread::yield_now();
                    }
                    indices.insert(entity_id, index);
                }
                let _ = sender.send(ChartEntityIndexWorkerResult {
                    key: result_key,
                    indices,
                });
            });
        if worker_started.is_ok() {
            self.chart_entity_index_worker = Some(ChartEntityIndexWorker {
                key: worker_key,
                receiver,
            });
            ctx.request_repaint_after(Duration::from_millis(16));
            (Arc::new(HashMap::new()), true)
        } else {
            (self.cached_chart_entity_indices(), false)
        }
    }

    fn chart_analysis_entity_fallback(index_pending: bool) -> &'static str {
        if index_pending {
            "(preparing entity indexâ€¦)"
        } else {
            "(missing entity)"
        }
    }

    fn sorted_chart_entity_indices(&mut self) -> Arc<Vec<usize>> {
        let graph_revision = self.most_connected_graph_revision;
        if let Some((chart_id, sort, cached_revision, indices)) = &self.chart_entity_order_cache
            && *chart_id == self.case.active_chart_id
            && *sort == self.entity_sort
            && *cached_revision == graph_revision
        {
            return Arc::clone(indices);
        }

        let mut indices: Vec<usize> = (0..self.case.entities.len()).collect();
        match self.entity_sort {
            EntitySort::Name => indices.sort_by_cached_key(|index| {
                self.case.entities[*index]
                    .name
                    .chars()
                    .flat_map(char::to_lowercase)
                    .collect::<String>()
            }),
            EntitySort::Type => indices.sort_by_cached_key(|index| {
                let entity = &self.case.entities[*index];
                (
                    entity
                        .kind
                        .chars()
                        .flat_map(char::to_lowercase)
                        .collect::<String>(),
                    entity.name.clone(),
                )
            }),
            EntitySort::Connections => {}
        }
        let indices = Arc::new(indices);
        self.chart_entity_order_cache = Some((
            self.case.active_chart_id,
            self.entity_sort,
            graph_revision,
            Arc::clone(&indices),
        ));
        indices
    }

    fn cached_or_request_chart_entity_indices(
        &mut self,
        context: &egui::Context,
    ) -> Option<Arc<Vec<usize>>> {
        let key = ChartEntityOrderWorkerKey {
            chart_id: self.case.active_chart_id,
            graph_revision: self.most_connected_graph_revision,
            sort: self.entity_sort,
        };
        if let Some((chart_id, sort, revision, indices)) = &self.chart_entity_order_cache
            && (*chart_id, *sort, *revision) == (key.chart_id, key.sort, key.graph_revision)
        {
            return Some(Arc::clone(indices));
        }
        if self.case.entities.len() <= DENSE_CHART_ENTITY_ORDER_WORKER_THRESHOLD {
            return Some(self.sorted_chart_entity_indices());
        }

        if self
            .chart_entity_order_worker
            .as_ref()
            .is_some_and(|worker| worker.key != key)
            && let Some(worker) = self.chart_entity_order_worker.take()
        {
            worker.cancel.store(true, Ordering::Release);
        }
        if self
            .chart_entity_order_snapshot
            .as_ref()
            .is_some_and(|snapshot| snapshot.key != key)
        {
            self.chart_entity_order_snapshot = None;
        }
        let completed = self
            .chart_entity_order_worker
            .as_ref()
            .filter(|worker| worker.key == key)
            .map(|worker| worker.receiver.try_recv());
        match completed {
            Some(Ok(result)) => {
                self.chart_entity_order_worker = None;
                if result.key == key && result.indices.len() == self.case.entities.len() {
                    let indices = Arc::new(result.indices);
                    self.chart_entity_order_cache = Some((
                        key.chart_id,
                        key.sort,
                        key.graph_revision,
                        Arc::clone(&indices),
                    ));
                    return Some(indices);
                }
            }
            Some(Err(mpsc::TryRecvError::Disconnected)) => {
                self.chart_entity_order_worker = None;
            }
            Some(Err(mpsc::TryRecvError::Empty)) | None => {}
        }

        if self.chart_entity_order_worker.is_none() {
            if self.chart_entity_order_snapshot.is_none() {
                self.chart_entity_order_snapshot = Some(ChartEntityOrderSnapshot {
                    key: key.clone(),
                    next_index: 0,
                    entities: Vec::with_capacity(self.case.entities.len()),
                });
            }
            let snapshot_started = Instant::now();
            let snapshot = self
                .chart_entity_order_snapshot
                .as_mut()
                .expect("dense entity order snapshot initialized");
            let next_index = (snapshot.next_index + DENSE_CHART_SNAPSHOT_BATCH_SIZE)
                .min(self.case.entities.len());
            for index in snapshot.next_index..next_index {
                let entity = &self.case.entities[index];
                snapshot
                    .entities
                    .push((index, entity.name.clone(), entity.kind.clone()));
            }
            snapshot.next_index = next_index;
            record_chart_diagnostic(
                "chart_sidebar_order_snapshot_batch",
                snapshot_started.elapsed(),
                next_index,
                self.case.links.len(),
                0,
            );
            if next_index < self.case.entities.len() {
                context.request_repaint_after(Duration::from_millis(16));
                return None;
            }
            let entities = self
                .chart_entity_order_snapshot
                .take()
                .expect("dense entity order snapshot complete")
                .entities;
            let worker_key = key.clone();
            let (sender, receiver) = mpsc::channel();
            let cancel = Arc::new(AtomicBool::new(false));
            let worker_cancel = Arc::clone(&cancel);
            let worker_started = std::thread::Builder::new()
                .name("chart-entity-order".into())
                .spawn(move || {
                    let mut keyed_indices = Vec::with_capacity(entities.len());
                    for (position, (index, name, kind)) in entities.into_iter().enumerate() {
                        if position % 512 == 0 && worker_cancel.load(Ordering::Acquire) {
                            return;
                        }
                        let sort_key = match worker_key.sort {
                            EntitySort::Name => (name.to_lowercase(), String::new()),
                            EntitySort::Type => (kind.to_lowercase(), name),
                            EntitySort::Connections => unreachable!(),
                        };
                        keyed_indices.push((index, sort_key));
                    }
                    keyed_indices.sort_by(|(left_index, left_key), (right_index, right_key)| {
                        left_key
                            .cmp(right_key)
                            .then_with(|| left_index.cmp(right_index))
                    });
                    if !worker_cancel.load(Ordering::Acquire) {
                        let indices = keyed_indices.into_iter().map(|(index, _)| index).collect();
                        let _ = sender.send(ChartEntityOrderWorkerResult {
                            key: worker_key,
                            indices,
                        });
                    }
                });
            if worker_started.is_ok() {
                self.chart_entity_order_worker = Some(ChartEntityOrderWorker {
                    key,
                    cancel,
                    receiver,
                });
            } else {
                return Some(self.sorted_chart_entity_indices());
            }
        }

        context.request_repaint_after(Duration::from_millis(16));
        None
    }

    fn new_saved_sql_search_draft(&self, id: Uuid) -> Result<SavedSqlSearch, String> {
        saved_sql_search_from_draft(
            id,
            &self.sql_saved_search_name,
            &self.sql_path,
            &self.sql_series,
            &self.sql_query,
            &self.sql_parameter_text,
            if self.sql_seed_query_mode {
                Some(self.sql_seed_parameter_name.as_str())
            } else {
                self.sql_review_dynamic_seed_parameter_name.as_deref()
            },
        )
    }

    fn sql_search_name_conflicts(&self, name: &str, except_id: Option<Uuid>) -> bool {
        self.case.saved_sql_searches.iter().any(|search| {
            Some(search.id) != except_id && search.name.eq_ignore_ascii_case(name.trim())
        })
    }

    fn save_sql_review_search_as_new(&mut self) {
        let id = Uuid::new_v4();
        let search = match self.new_saved_sql_search_draft(id) {
            Ok(search) => search,
            Err(error) => {
                self.status = format!("SQL SEARCH NOT SAVED Â· {error}");
                return;
            }
        };
        if self.sql_search_name_conflicts(&search.name, None) {
            self.status = format!(
                "SQL SEARCH NOT SAVED Â· a saved query named {} already exists",
                search.name
            );
            return;
        }
        self.sql_saved_search_name = search.name.clone();
        self.case.saved_sql_searches.push(search);
        self.mark_case_modified();
        self.sql_saved_search_id = Some(id);
        self.sql_loaded_saved_search_id = Some(id);
        self.status = "SQL SEARCH SAVED IN CASE Â· SAVE CASE TO KEEP IT".into();
    }

    fn update_sql_review_search(&mut self) {
        let Some(id) = self.sql_saved_search_id else {
            return;
        };
        let Some(index) = self
            .case
            .saved_sql_searches
            .iter()
            .position(|search| search.id == id)
        else {
            self.sql_saved_search_id = None;
            self.sql_loaded_saved_search_id = None;
            self.status = "SQL SEARCH NOT UPDATED Â· SELECT A SAVED QUERY".into();
            return;
        };
        let search = match self.new_saved_sql_search_draft(id) {
            Ok(search) => search,
            Err(error) => {
                self.status = format!("SQL SEARCH NOT UPDATED Â· {error}");
                return;
            }
        };
        if self.sql_search_name_conflicts(&search.name, Some(id)) {
            self.status = format!(
                "SQL SEARCH NOT UPDATED Â· a saved query named {} already exists",
                search.name
            );
            return;
        }
        self.sql_saved_search_name = search.name.clone();
        self.case.saved_sql_searches[index] = search;
        self.mark_case_modified();
        self.sql_loaded_saved_search_id = Some(id);
        self.status = "SQL SEARCH UPDATED IN CASE Â· SAVE CASE TO KEEP IT".into();
    }

    fn load_sql_review_search(&mut self) {
        let Some(search) = self
            .sql_saved_search_id
            .and_then(|id| {
                self.case
                    .saved_sql_searches
                    .iter()
                    .find(|search| search.id == id)
            })
            .cloned()
        else {
            self.status = "SQL SEARCH NOT LOADED Â· SELECT A SAVED QUERY".into();
            return;
        };
        let search_id = search.id;
        self.sql_saved_search_name = search.name.clone();
        self.sql_path = search.database_path;
        self.sql_series = search.series;
        self.sql_query = search.query;
        self.sql_parameter_text = format_sql_parameters(&search.parameters);
        if let Some(seed_parameter_name) = &search.seed_parameter_name {
            self.sql_seed_parameter_name = seed_parameter_name.clone();
        }
        self.sql_review_dynamic_seed_parameter_name = search.seed_parameter_name;
        self.sql_seed_query_mode = false;
        self.sql_seed_page_offset = 0;
        self.sql_cleared_parameter_draft = None;
        self.sql_validation_preview = None;
        self.sql_skipped_endpoints.clear();
        self.sql_loaded_saved_search_id = Some(search_id);
        self.status = "SQL SEARCH LOADED Â· REBIND CHART SEEDS IF NEEDED, THEN VALIDATE".into();
    }

    fn prepare_saved_sql_search_for_automation(&mut self) {
        if self.data_mode != DataMode::SqlRegressions {
            self.status = "SQL AUTOMATION DRAFT NOT PREPARED Â· OPEN SQL REVIEW FIRST".into();
            return;
        }
        let Some(search_id) = self.sql_saved_search_id else {
            self.status =
                "SQL AUTOMATION DRAFT NOT PREPARED Â· SELECT AND LOAD A SAVED SEARCH".into();
            return;
        };
        if self.sql_loaded_saved_search_id != Some(search_id) {
            self.status =
                "SQL AUTOMATION DRAFT NOT PREPARED Â· LOAD THE SELECTED SAVED SEARCH FIRST".into();
            return;
        }
        let Some(search) = self
            .case
            .saved_sql_searches
            .iter()
            .find(|search| search.id == search_id)
        else {
            self.status =
                "SQL AUTOMATION DRAFT NOT PREPARED Â· SELECT A SAVED SEARCH IN THIS CASE".into();
            return;
        };
        let seed_name = search
            .seed_parameter_name
            .as_deref()
            .map(normalize_sql_parameter_name);
        let parameters = match parse_sql_parameters(&self.sql_parameter_text) {
            Ok(parameters) => parameters,
            Err(error) => {
                self.status = format!("SQL AUTOMATION DRAFT NOT PREPARED Â· {error}");
                return;
            }
        };
        let removed_seed = seed_name.as_ref().is_some_and(|seed_name| {
            parameters
                .iter()
                .any(|(name, _)| normalize_sql_parameter_name(name) == *seed_name)
        });
        let parameters = if let Some(seed_name) = seed_name.as_ref() {
            parameters
                .into_iter()
                .filter(|(name, _)| normalize_sql_parameter_name(name) != *seed_name)
                .collect::<Vec<_>>()
        } else {
            parameters
        };
        self.sql_parameter_text = format_sql_parameters(&parameters);
        self.sql_seed_query_mode = false;
        self.sql_review_dynamic_seed_parameter_name = None;
        self.sql_seed_page_offset = 0;
        self.sql_validation_preview = None;
        self.sql_skipped_endpoints.clear();
        self.automation_job_name = format!("{} automation", self.sql_saved_search_name.trim());
        self.status = if let Some(seed_name) = seed_name {
            if removed_seed {
                format!(
                    "SQL AUTOMATION DRAFT READY Â· removed chart-bound parameter {seed_name} Â· SQL predicate was kept and may still filter results; review or edit it, then validate"
                )
            } else {
                format!(
                    "SQL AUTOMATION DRAFT READY Â· chart-bound parameter {seed_name} had no saved value Â· SQL predicate was kept and may still filter results; review or edit it, then validate"
                )
            }
        } else {
            "SQL AUTOMATION DRAFT READY Â· saved SQL parameters were kept Â· review the query and parameters, then validate".into()
        };
    }

    fn delete_sql_review_search(&mut self) {
        let Some(id) = self.sql_saved_search_id else {
            return;
        };
        let previous_count = self.case.saved_sql_searches.len();
        self.case
            .saved_sql_searches
            .retain(|search| search.id != id);
        if self.case.saved_sql_searches.len() != previous_count {
            self.sql_saved_search_id = None;
            self.sql_loaded_saved_search_id = None;
            self.sql_saved_search_name.clear();
            self.status = "SQL SEARCH REMOVED FROM CASE Â· SAVE CASE TO KEEP THE CHANGE".into();
        }
    }

    fn export_saved_sql_search_package(&mut self) {
        let Some(id) = self.sql_saved_search_id else {
            self.status = "SQL SEARCH PACKAGE EXPORT FAILED Â· select a saved search".into();
            return;
        };
        let Some(search) = self
            .case
            .saved_sql_searches
            .iter()
            .find(|search| search.id == id)
            .cloned()
        else {
            self.status = "SQL SEARCH PACKAGE EXPORT FAILED Â· saved search not found".into();
            return;
        };
        let output_path = self.sql_saved_search_package_export_path.trim();
        if output_path.is_empty() {
            self.status = "SQL SEARCH PACKAGE EXPORT FAILED Â· enter an output path".into();
            return;
        }
        match write_saved_sql_search_package(&self.case, &self.case_path, &search, output_path) {
            Ok(()) => {
                self.status = format!(
                    "SQL SEARCH PACKAGE EXPORTED Â· {} Â· {output_path}",
                    search.name
                );
            }
            Err(error) => self.status = format!("SQL SEARCH PACKAGE EXPORT FAILED Â· {error}"),
        }
    }

    fn import_saved_sql_search_package(&mut self) {
        let input_path = self.sql_saved_search_package_import_path.trim();
        if input_path.is_empty() {
            self.status = "SQL SEARCH PACKAGE IMPORT FAILED Â· enter a package path".into();
            return;
        }
        let name_override = (!self.sql_saved_search_package_import_name.trim().is_empty())
            .then(|| self.sql_saved_search_package_import_name.trim().to_owned());
        let database_path_override = (!self
            .sql_saved_search_package_import_database
            .trim()
            .is_empty())
        .then(|| {
            self.sql_saved_search_package_import_database
                .trim()
                .to_owned()
        });
        let series_override = (!self
            .sql_saved_search_package_import_series
            .trim()
            .is_empty())
        .then(|| {
            self.sql_saved_search_package_import_series
                .trim()
                .to_owned()
        });
        let result = read_saved_sql_search_package(input_path).and_then(|package| {
            saved_sql_search_from_package(
                package.search,
                package.database_base_path.as_deref(),
                name_override.as_deref(),
                database_path_override.as_deref(),
                series_override.as_deref(),
            )
        });
        let search = match result {
            Ok(search) => search,
            Err(error) => {
                self.status = format!("SQL SEARCH PACKAGE IMPORT FAILED Â· {error}");
                return;
            }
        };
        if self.sql_search_name_conflicts(&search.name, None) {
            self.status = format!(
                "SQL SEARCH PACKAGE IMPORT FAILED Â· a saved query named {} already exists",
                search.name
            );
            return;
        }
        self.sql_saved_search_id = Some(search.id);
        self.sql_saved_search_name = search.name.clone();
        self.case.saved_sql_searches.push(search);
        self.mark_case_modified();
        self.load_sql_review_search();
        self.status =
            "SQL SEARCH PACKAGE IMPORTED Â· LOADED FOR REVIEW Â· NOT EXECUTED Â· SAVE CASE TO KEEP"
                .into();
    }

    fn show_saved_sql_search_catalog(&mut self, ui: &mut egui::Ui) {
        if self.sql_saved_search_id.is_some_and(|id| {
            !self
                .case
                .saved_sql_searches
                .iter()
                .any(|search| search.id == id)
        }) {
            self.sql_saved_search_id = None;
            self.sql_loaded_saved_search_id = None;
            self.sql_saved_search_name.clear();
        }
        let saved_searches: Vec<(Uuid, String, String)> = self
            .case
            .saved_sql_searches
            .iter()
            .map(|search| (search.id, search.name.clone(), search.database_path.clone()))
            .collect();
        let mut action = None;
        egui::CollapsingHeader::new(format!(
            "SAVED SQL SEARCHES Â· {}",
            saved_searches.len()
        ))
        .id_salt("sql_review_saved_searches")
        .default_open(false)
        .show(ui, |ui| {
            ui.label(
                egui::RichText::new(
                    "Case-local query definitions only Â· loading never runs SQL or creates a snapshot. Chart-seed values are rebound from the current selection.",
                )
                .small()
                .color(egui::Color32::GRAY),
            );
            ui.horizontal_wrapped(|ui| {
                let selected_text = self
                    .sql_saved_search_id
                    .and_then(|id| saved_searches.iter().find(|(search_id, _, _)| *search_id == id))
                    .map(|(_, name, _)| name.as_str())
                    .unwrap_or("Choose saved query");
                let selection_changed = egui::ComboBox::from_id_salt("sql_review_saved_search_picker")
                    .selected_text(selected_text)
                    .show_ui(ui, |ui| {
                        let mut selected = self.sql_saved_search_id;
                        ui.selectable_value(&mut selected, None, "Choose saved query");
                        for (id, name, _) in &saved_searches {
                            ui.selectable_value(&mut selected, Some(*id), name);
                        }
                        if selected != self.sql_saved_search_id {
                            self.sql_saved_search_id = selected;
                            selected
                        } else {
                            None
                        }
                    })
                    .inner
                    .flatten();
                if let Some(id) = selection_changed {
                    if let Some((_, name, _)) = saved_searches.iter().find(|(search_id, _, _)| *search_id == id) {
                        self.sql_saved_search_name = name.clone();
                    }
                }
                let selected_exists = self.sql_saved_search_id.is_some_and(|id| {
                    saved_searches.iter().any(|(search_id, _, _)| *search_id == id)
                });
                if ui
                    .add_enabled(selected_exists, egui::Button::new("Load"))
                    .clicked()
                {
                    action = Some("load");
                }
                if ui
                    .add_enabled(selected_exists, egui::Button::new("Update selected"))
                    .clicked()
                {
                    action = Some("update");
                }
                if ui
                    .add_enabled(selected_exists, egui::Button::new("Delete"))
                    .clicked()
                {
                    action = Some("delete");
                }
            });
            if let Some(search) = self.sql_saved_search_id.and_then(|id| {
                self.case.saved_sql_searches.iter().find(|search| search.id == id)
            }) {
                if search.seed_parameter_name.is_some() {
                    ui.label(
                        egui::RichText::new(
                            "This search was chart-seeded. Recurring automation cannot retain that selected chart ID; remove the bound value and review the SQL predicate first.",
                        )
                        .small()
                        .color(egui::Color32::from_rgb(236, 174, 83)),
                    );
                } else {
                    ui.label(
                        egui::RichText::new(
                            "Prepare the loaded saved query as an automation draft; SQL parameters are retained and the query must be validated before saving a job.",
                        )
                        .small()
                        .color(egui::Color32::GRAY),
                    );
                }
                let loaded_selected_search = self.sql_loaded_saved_search_id == Some(search.id);
                let button_label = if search.seed_parameter_name.is_some() {
                    "Prepare unseeded automation draft"
                } else {
                    "Prepare automation draft"
                };
                if ui
                    .add_enabled(
                        loaded_selected_search,
                        egui::Button::new(button_label),
                    )
                    .on_disabled_hover_text("Load the selected saved search before preparing its automation draft.")
                    .clicked()
                {
                    action = Some("prepare_automation");
                }
            }
            if let Some(id) = self.sql_saved_search_id
                && let Some((_, _, database_path)) = saved_searches
                    .iter()
                    .find(|(search_id, _, _)| *search_id == id)
            {
                ui.label(
                    egui::RichText::new(format!("Saved SQLite file Â· {database_path}"))
                        .small()
                        .color(egui::Color32::GRAY),
                );
            }
            ui.horizontal_wrapped(|ui| {
                ui.label("Name");
                ui.add(
                    egui::TextEdit::singleline(&mut self.sql_saved_search_name)
                        .hint_text("Reusable search name")
                        .desired_width(190.0),
                );
                if ui.button("Save as new search").clicked() {
                    action = Some("save_new");
                }
            });
            egui::CollapsingHeader::new("Import/export query package")
                .id_salt("sql_search_package_exchange")
                .default_open(false)
                .show(ui, |ui| {
                    ui.label(
                        egui::RichText::new(
                            "Definition-only JSON Â· import never runs SQL or creates a snapshot.",
                        )
                        .small()
                        .color(egui::Color32::GRAY),
                    );
                    ui.horizontal_wrapped(|ui| {
                        ui.label("Import JSON");
                        ui.add(
                            egui::TextEdit::singleline(
                                &mut self.sql_saved_search_package_import_path,
                            )
                            .hint_text("Saved search package path")
                            .desired_width(260.0),
                        );
                        if ui.button("Import package").clicked() {
                            action = Some("import_package");
                        }
                    });
                    egui::CollapsingHeader::new("Adapt imported search (optional)")
                        .id_salt("sql_search_package_overrides")
                        .show(ui, |ui| {
                            ui.label(
                                egui::RichText::new(
                                    "Blank fields keep the package name and series, or rebase its relative database path from the exporting case.",
                                )
                                .small()
                                .color(egui::Color32::GRAY),
                            );
                            ui.horizontal_wrapped(|ui| {
                                ui.label("Name");
                                ui.add(
                                    egui::TextEdit::singleline(
                                        &mut self.sql_saved_search_package_import_name,
                                    )
                                    .hint_text("Keep package name")
                                    .desired_width(160.0),
                                );
                                ui.label("Database");
                                ui.add(
                                    egui::TextEdit::singleline(
                                        &mut self.sql_saved_search_package_import_database,
                                    )
                                    .hint_text("Rebase or override")
                                    .desired_width(220.0),
                                );
                                ui.label("Series");
                                ui.add(
                                    egui::TextEdit::singleline(
                                        &mut self.sql_saved_search_package_import_series,
                                    )
                                    .hint_text("Keep package series")
                                    .desired_width(180.0),
                                );
                            });
                        });
                    ui.horizontal_wrapped(|ui| {
                        ui.label("Export JSON");
                        ui.add(
                            egui::TextEdit::singleline(
                                &mut self.sql_saved_search_package_export_path,
                            )
                            .hint_text("Output package path")
                            .desired_width(260.0),
                        );
                        if ui
                            .add_enabled(
                                self.sql_saved_search_id.is_some(),
                                egui::Button::new("Export selected"),
                            )
                            .clicked()
                        {
                            action = Some("export_package");
                        }
                    });
                });
        });
        match action {
            Some("load") => self.load_sql_review_search(),
            Some("save_new") => self.save_sql_review_search_as_new(),
            Some("update") => self.update_sql_review_search(),
            Some("delete") => self.delete_sql_review_search(),
            Some("import_package") => self.import_saved_sql_search_package(),
            Some("export_package") => self.export_saved_sql_search_package(),
            Some("prepare_automation") => self.prepare_saved_sql_search_for_automation(),
            _ => {}
        }
    }

    fn start_proximity_analysis(&mut self, origin: Uuid) {
        if self.proximity_analysis_worker.is_some() || self.proximity_analysis_snapshot.is_some() {
            return;
        }
        let chart_id = self.case.active_chart_id;
        let graph_revision = self.most_connected_graph_revision;
        self.proximity_analysis_snapshot = Some(ProximityAnalysisSnapshot {
            chart_id,
            graph_revision,
            origin,
            entities: Vec::with_capacity(self.case.entities.len()),
            links: Vec::with_capacity(self.case.links.len()),
            next_entity: 0,
            next_link: 0,
        });
        self.selected_entities.clear();
        self.selected_entities.insert(origin);
        self.selected = Some(origin);
        self.selected_link = None;
        self.chart_focus = Some(origin);
        self.set_chart_focus_group(None);
        self.page = WorkspacePage::Chart;
        self.show_timeline = false;
        self.status =
            "GROUPED CONTACT TOPOLOGY SNAPSHOT PREPARING Â· CHART REMAINS RESPONSIVE".into();
    }

    fn poll_proximity_analysis_worker(&mut self, ctx: &egui::Context) {
        if self.proximity_analysis_snapshot.is_some() {
            let stale = self
                .proximity_analysis_snapshot
                .as_ref()
                .is_some_and(|snapshot| {
                    snapshot.chart_id != self.case.active_chart_id
                        || snapshot.graph_revision != self.most_connected_graph_revision
                        || self.selected != Some(snapshot.origin)
                });
            if stale {
                self.proximity_analysis_snapshot = None;
                self.status =
                    "TOPOLOGY SNAPSHOT DISCARDED Â· CHART OR SELECTION CHANGED WHILE PREPARING"
                        .into();
                return;
            }

            let snapshot_started = Instant::now();
            let snapshot_complete = {
                let snapshot = self
                    .proximity_analysis_snapshot
                    .as_mut()
                    .expect("topology snapshot remains available while copying");
                let mut remaining = TOPOLOGY_SNAPSHOT_BATCH_SIZE;
                let entity_end = (snapshot.next_entity + remaining).min(self.case.entities.len());
                for entity in &self.case.entities[snapshot.next_entity..entity_end] {
                    snapshot
                        .entities
                        .push((entity.id, entity.name.clone(), entity.kind.clone()));
                }
                remaining -= entity_end - snapshot.next_entity;
                snapshot.next_entity = entity_end;
                let link_end = (snapshot.next_link + remaining).min(self.case.links.len());
                for link in &self.case.links[snapshot.next_link..link_end] {
                    snapshot.links.push((link.from, link.to, link.directed));
                }
                snapshot.next_link = link_end;
                snapshot.next_entity == self.case.entities.len()
                    && snapshot.next_link == self.case.links.len()
            };
            record_chart_diagnostic(
                "topology_worker_snapshot_batch",
                snapshot_started.elapsed(),
                self.proximity_analysis_snapshot
                    .as_ref()
                    .map_or(0, |snapshot| snapshot.next_entity),
                self.proximity_analysis_snapshot
                    .as_ref()
                    .map_or(0, |snapshot| snapshot.next_link),
                0,
            );
            if !snapshot_complete {
                ctx.request_repaint_after(Duration::from_millis(16));
                return;
            }

            let snapshot = self
                .proximity_analysis_snapshot
                .take()
                .expect("complete topology snapshot is moved into the worker");
            let (sender, receiver) = mpsc::channel();
            self.proximity_analysis_worker = Some(receiver);
            self.status = "GROUPED CONTACT TOPOLOGY RUNNING Â· CHART REMAINS RESPONSIVE".into();
            thread::spawn(move || {
                let analysis = proximity::analyze(
                    snapshot
                        .entities
                        .iter()
                        .map(|(id, name, _)| (*id, name.as_str())),
                    snapshot.links.iter().copied(),
                    snapshot.origin,
                );
                let entity_names = snapshot
                    .entities
                    .into_iter()
                    .map(|(id, name, kind)| (id, (name, kind)))
                    .collect();
                let _ = sender.send(ProximityAnalysisWorkerResult {
                    chart_id: snapshot.chart_id,
                    graph_revision: snapshot.graph_revision,
                    origin: snapshot.origin,
                    entity_names,
                    analysis,
                });
            });
            ctx.request_repaint();
            return;
        }

        let result = self
            .proximity_analysis_worker
            .as_ref()
            .map(Receiver::try_recv);
        match result {
            Some(Ok(result)) => {
                self.proximity_analysis_worker = None;
                if !proximity_analysis_result_matches(
                    self.case.active_chart_id,
                    self.most_connected_graph_revision,
                    self.selected,
                    &result,
                ) {
                    self.status =
                        "TOPOLOGY RESULT DISCARDED Â· CHART OR SELECTION CHANGED WHILE ANALYZING"
                            .into();
                    return;
                }
                self.apply_proximity_analysis(
                    result.origin,
                    result.analysis,
                    Some(result.entity_names),
                );
            }
            Some(Err(mpsc::TryRecvError::Disconnected)) => {
                self.proximity_analysis_worker = None;
                self.status = "GROUPED CONTACT TOPOLOGY FAILED Â· WORKER STOPPED".into();
            }
            Some(Err(mpsc::TryRecvError::Empty)) => {
                ctx.request_repaint_after(Duration::from_millis(50));
            }
            None => {}
        }
    }

    fn start_community_analysis(&mut self, ctx: &egui::Context) {
        if self.community_analysis_worker.is_some() {
            return;
        }
        let chart_id = self.case.active_chart_id;
        let graph_revision = self.most_connected_graph_revision;
        let entities: Vec<_> = self
            .case
            .entities
            .iter()
            .map(|entity| (entity.id, entity.name.clone()))
            .collect();
        let links: Vec<_> = self
            .case
            .links
            .iter()
            .map(|link| (link.from, link.to, link.directed))
            .collect();
        let (sender, receiver) = mpsc::channel();
        self.community_analysis_worker = Some(receiver);
        self.community_analysis = None;
        self.topology_portal_route_selection.clear();
        self.community_graph_edge_offset = 0;
        self.chart_topology_focus = None;
        self.topology_focus_min_level = None;
        self.topology_focus_render_data = None;
        self.topology_focus_worker = None;
        self.selected_community_interaction = None;
        self.status = "COMMUNITY DETECTION RUNNING Â· CHART REMAINS RESPONSIVE".into();
        let context = ctx.clone();
        thread::spawn(move || {
            let mut analysis = detected_community_analysis_snapshot(&entities, &links);
            analysis.quotient_positions = community_quotient_layout(&analysis);
            analysis.hierarchy_positions = community_hierarchy_quotient_layout(&analysis);
            let _ = sender.send(CommunityAnalysisWorkerResult {
                chart_id,
                graph_revision,
                analysis,
            });
            context.request_repaint();
        });
    }

    fn start_topology_focus_render(&mut self, communities: HashSet<usize>, ctx: &egui::Context) {
        let Some(analysis) = self.community_analysis.as_ref().cloned() else {
            return;
        };
        self.chart_topology_focus = Some(communities.clone());
        self.topology_focus_render_data = None;
        let (sender, receiver) = mpsc::channel();
        self.topology_focus_worker = Some(receiver);
        let context = ctx.clone();
        thread::spawn(move || {
            let render_data = dense_topology_focus_render_data(&analysis, communities);
            let _ = sender.send(render_data);
            context.request_repaint();
        });
    }

    fn poll_topology_focus_worker(&mut self, ctx: &egui::Context) {
        let result = self.topology_focus_worker.as_ref().map(Receiver::try_recv);
        match result {
            Some(Ok(render_data)) => {
                if self.chart_topology_focus.as_ref() == Some(&render_data.communities) {
                    self.topology_focus_render_data = Some(std::sync::Arc::new(render_data));
                }
                self.topology_focus_worker = None;
                ctx.request_repaint();
            }
            Some(Err(mpsc::TryRecvError::Disconnected)) => {
                self.topology_focus_worker = None;
                self.status = "PARENT TOPOLOGY LAYOUT FAILED Â· WORKER STOPPED".into();
            }
            Some(Err(mpsc::TryRecvError::Empty)) => {
                ctx.request_repaint_after(Duration::from_millis(16));
            }
            None => {}
        }
    }

    fn poll_community_analysis_worker(&mut self, ctx: &egui::Context) {
        let result = self
            .community_analysis_worker
            .as_ref()
            .map(Receiver::try_recv);
        match result {
            Some(Ok(result)) => {
                self.community_analysis_worker = None;
                if result.chart_id != self.case.active_chart_id
                    || result.graph_revision != self.most_connected_graph_revision
                {
                    self.status =
                        "COMMUNITY RESULT DISCARDED Â· CHART CHANGED WHILE ANALYZING".into();
                    return;
                }
                let large_chart_initial_zoom =
                    dense_topology_initial_overview_zoom(&result.analysis);
                self.community_analysis = Some(std::sync::Arc::new(result.analysis));
                if self.case.entities.len() > DENSE_CHART_GROUP_OVERVIEW_LIMIT
                    && self.chart_focus_group.is_none()
                {
                    // A large chart should open its detected graph in the
                    // coarsest quotient overview. Finer communities remain
                    // reachable by zooming in or clicking a parent node.
                    self.chart_zoom = large_chart_initial_zoom;
                    self.chart_pan = egui::Vec2::ZERO;
                    self.sync_active_chart_viewport();
                }
                if let Some(worker) = self.dense_entity_overview_worker.take() {
                    worker.cancel.store(true, Ordering::Release);
                }
                if let Some(cache) = self.chart_entity_position_cache.as_mut() {
                    cache.dense_overview = None;
                }
                self.status = "COMMUNITY DETECTION COMPLETE".into();
            }
            Some(Err(mpsc::TryRecvError::Disconnected)) => {
                self.community_analysis_worker = None;
                self.status = "COMMUNITY DETECTION FAILED Â· WORKER STOPPED".into();
            }
            Some(Err(mpsc::TryRecvError::Empty)) => {
                ctx.request_repaint_after(Duration::from_millis(50));
            }
            None => {}
        }
    }

    #[cfg(test)]
    fn map_entity_contacts(&mut self, origin: Uuid) {
        let analysis = proximity::analyze(
            self.case
                .entities
                .iter()
                .map(|entity| (entity.id, entity.name.as_str())),
            self.case
                .links
                .iter()
                .map(|link| (link.from, link.to, link.directed)),
            origin,
        );
        self.apply_proximity_analysis(origin, analysis, None);
    }

    fn apply_proximity_analysis(
        &mut self,
        origin: Uuid,
        analysis: proximity::Analysis,
        entity_names: Option<HashMap<Uuid, (String, String)>>,
    ) {
        if let Some(names) = entity_names {
            self.proximity_entity_names_cache = Some(ProximityEntityNamesCache {
                chart_id: self.case.active_chart_id,
                graph_revision: self.most_connected_graph_revision,
                names: Arc::new(names),
            });
        }
        self.network_proximity_analysis = Some((origin, std::sync::Arc::new(analysis)));
        self.selected_proximity_group = None;
        self.selected_proximity_interaction = None;
        self.selected_entities.clear();
        self.selected_entities.insert(origin);
        self.selected = Some(origin);
        self.selected_link = None;
        self.chart_focus = Some(origin);
        self.set_chart_focus_group(None);
        self.chart_fit_entities = None;
        self.chart_fit_path = None;
        self.chart_focus_link = None;
        self.clear_path_result();
        self.sql_source_focus = None;
        self.page = WorkspacePage::Chart;
        self.show_timeline = false;
        self.status = "GROUPED CONTACT TOPOLOGY BUILT FROM SELECTED ENTITY".into();
    }

    fn show_sql_result_mapping_help(ui: &mut egui::Ui, id: &'static str) {
        egui::CollapsingHeader::new("SQL result column mapping")
            .id_salt(id)
            .show(ui, |ui| {
                ui.label("Required: source and target. Include connection_id when the source has a stable relationship ID.");
                ui.label("Optional endpoint columns: source_type, target_type, source_entity_id, target_entity_id, source_representation, target_representation.");
                ui.label("Other optional columns: relationship, date, confidence (1â€“3), directed, source_reference, notes.");
                ui.label("Endpoint properties use source_attribute:<name> and target_attribute:<name>; relationship properties use connection_attribute:<name>.");
                ui.label("Representations: Icon, Theme line, Event frame, Box, Circle, Text block. Rows for the same entity must use one representation.");
                ui.label("Schema templates project recognized representation columns from the relationship table or joined entity tables.");
                ui.monospace("SELECT source_name AS source, target_name AS target, 'Event frame' AS source_representation, amount AS \"connection_attribute:amount\"");
            });
    }

    fn sync_active_chart_viewport(&mut self) {
        self.chart_zoom = clamp_chart_zoom(self.chart_zoom);
        if self.case.active_chart_zoom != self.chart_zoom
            || self.case.active_chart_pan != [self.chart_pan.x, self.chart_pan.y]
        {
            self.case_dirty_hint = true;
        }
        self.case.active_chart_zoom = self.chart_zoom;
        self.case.active_chart_pan = [self.chart_pan.x, self.chart_pan.y];
    }

    fn mark_case_modified(&mut self) {
        self.case_dirty_hint = true;
    }

    fn reset_chart_creation_drafts(&mut self) {
        self.new_link_from = None;
        self.new_link_to = None;
        self.new_link_from_search.clear();
        self.new_link_to_search.clear();
        self.new_link_label = "ASSOCIATED WITH".into();
        self.new_entity_type_text.clear();
        self.new_link_type_text.clear();
        self.chart_label_creation_armed = false;
        self.chart_label_drag_origin = None;
    }

    fn select_chart_entity(&mut self, entity_id: Uuid, extend_selection: bool) {
        self.selected_chart_label = None;
        self.selected_link = None;
        if extend_selection {
            if !self.selected_entities.insert(entity_id) {
                self.selected_entities.remove(&entity_id);
                if self.selected == Some(entity_id) {
                    self.selected = self.selected_entities.iter().min().copied();
                }
            } else {
                self.selected = Some(entity_id);
            }
            if self.selected_entities.is_empty() {
                self.selected = None;
            }
        } else {
            self.selected_entities.clear();
            self.selected_entities.insert(entity_id);
            self.selected = Some(entity_id);
        }
    }

    fn clear_chart_entity_selection(&mut self) {
        self.selected_entities.clear();
        self.selected = None;
        self.drag_entity_origins.clear();
        self.selected_chart_label = None;
        self.chart_label_drag_origin = None;
    }

    fn fit_all_entities(&mut self) {
        let entity_ids: Vec<Uuid> = self.case.entities.iter().map(|entity| entity.id).collect();
        let entity_count = entity_ids.len();
        self.chart_fit_entities = Some(entity_ids);
        self.chart_fit_path = None;
        self.chart_focus = None;
        self.chart_focus_link = None;
        self.set_chart_focus_group(None);
        self.sql_source_focus = None;
        self.clear_path_result();
        self.page = WorkspacePage::Chart;
        self.show_timeline = false;
        self.status = if entity_count == 0 {
            "CHART IS EMPTY".into()
        } else {
            format!("CHART VIEW FIT Â· {entity_count} ENTITIES")
        };
    }

    fn normalize_active_chart_coordinates(&mut self) {
        self.invalidate_chart_entity_position_cache();
        match rebase_case_chart_coordinates(&mut self.case) {
            Some((out_of_range_entities, entity_count, label_count)) => {
                self.status = format!(
                    "CHART COORDINATES NORMALIZED Â· {out_of_range_entities} OUT-OF-RANGE ENTITIES Â· {entity_count} ENTITIES AND {label_count} LABELS REBASED Â· SAVE CASE TO KEEP"
                );
            }
            None => self.status = "CHART COORDINATES ALREADY NORMALIZED".into(),
        }
    }

    fn select_chart_label(&mut self, label_id: Uuid) {
        self.clear_chart_entity_selection();
        self.selected_link = None;
        self.selected_chart_label = Some(label_id);
    }

    fn focus_chart_entity_group(&mut self, entity_ids: &[Uuid], label: &str) {
        let requested: HashSet<Uuid> = entity_ids.iter().copied().collect();
        let focused: Vec<Uuid> = self
            .case
            .entities
            .iter()
            .map(|entity| entity.id)
            .filter(|entity_id| requested.contains(entity_id))
            .collect();
        if focused.is_empty() {
            self.status = format!("NO {label} ENTITIES FOUND");
            return;
        }
        let focused_set: HashSet<Uuid> = focused.iter().copied().collect();
        self.chart_fit_entities = Some(focused.clone());
        self.chart_fit_path = None;
        self.chart_focus = None;
        self.chart_focus_link = None;
        self.set_chart_focus_group(Some(focused_set.clone()));
        if focused.len() <= DENSE_CHART_GROUP_OVERVIEW_LIMIT {
            self.selected_entities = focused_set;
        }
        self.selected = chart_focus_group_representative(&focused);
        self.selected_link = None;
        self.clear_path_result();
        self.sql_source_focus = None;
        self.timeline_range = None;
        self.page = WorkspacePage::Chart;
        self.show_timeline = false;
        self.status = format!("{label} Â· {} ENTITIES IN FOCUS", focused.len());
    }

    fn normalize_chart_entity_selection(&mut self) {
        let graph_revision = self.most_connected_graph_revision;
        let matching_dense_index_worker = self.case.entities.len() > DENSE_CHART_ENTITY_LIMIT
            && self
                .chart_entity_position_worker
                .as_ref()
                .is_some_and(|worker| {
                    worker.key.chart_id == self.case.active_chart_id
                        && worker.key.graph_revision == graph_revision
                });
        let dense_chart_index_will_be_built_by_chart = self.page == WorkspacePage::Chart
            && self.case.entities.len() > DENSE_CHART_ENTITY_LIMIT;
        if self.chart_entity_index_cache.is_none()
            && (matching_dense_index_worker || dense_chart_index_will_be_built_by_chart)
        {
            // The active geometry worker publishes this index with its positions. Defer
            // normalization until then rather than forcing a duplicate UI-thread build.
            // On the first dense Chart frame, this also lets the chart path start that worker.
            return;
        }
        let live_entities = self.cached_chart_entity_indices();
        self.selected_entities
            .retain(|entity_id| live_entities.contains_key(entity_id));
        match self.selected {
            Some(entity_id) if live_entities.contains_key(&entity_id) => {
                if !self.selected_entities.contains(&entity_id) {
                    self.selected_entities.clear();
                    self.selected_entities.insert(entity_id);
                }
            }
            Some(_) => self.selected = self.selected_entities.iter().min().copied(),
            None => self.selected_entities.clear(),
        }
    }

    fn switch_chart(&mut self, chart_id: Uuid) {
        if chart_id == self.case.active_chart_id {
            return;
        }
        let Some(position) = self
            .case
            .chart_tabs
            .iter()
            .position(|chart| chart.id == chart_id)
        else {
            self.status = "CHART TAB NO LONGER EXISTS".into();
            return;
        };
        self.sql_validation_preview = None;
        self.proximity_analysis_snapshot = None;
        self.proximity_analysis_worker = None;
        self.cancel_path_analysis_worker("SHORTEST PATH SEARCH CANCELLED Â· CHART CHANGED");
        self.sql_seed_page_offset = 0;
        self.sync_active_chart_viewport();
        let target = self.case.chart_tabs.remove(position);
        let outgoing_template = self.case.active_chart_template;
        self.case.chart_tabs.push(ChartDocument {
            id: self.case.active_chart_id,
            title: std::mem::replace(&mut self.case.active_chart_title, target.title),
            zoom: self.chart_zoom,
            pan: [self.chart_pan.x, self.chart_pan.y],
            coordinate_bounds: self.case.chart_coordinate_bounds,
            entities: std::mem::take(&mut self.case.entities),
            links: std::mem::take(&mut self.case.links),
            labels: std::mem::take(&mut self.case.labels),
            template_id: outgoing_template,
        });
        self.case.active_chart_id = target.id;
        self.case.chart_coordinate_bounds = target.coordinate_bounds;
        self.case.active_chart_template = target.template_id;
        self.case.active_chart_zoom = clamp_chart_zoom(target.zoom);
        self.case.active_chart_pan = target.pan;
        self.case.entities = target.entities;
        self.case.links = target.links;
        self.case.labels = target.labels;
        self.selected_chart_label = None;
        self.chart_label_creation_armed = false;
        self.chart_label_drag_origin = None;
        self.chart_zoom = self.case.active_chart_zoom;
        self.chart_pan = chart_pan_from_saved(target.pan);
        self.reset_chart_creation_drafts();
        self.chart_creation_options_cache = None;
        self.invalidate_chart_entity_position_cache();
        self.clear_chart_entity_selection();
        self.selected_link = None;
        self.chart_focus = None;
        self.chart_focus_link = None;
        self.chart_fit_entities = None;
        self.chart_fit_path = None;
        self.set_chart_focus_group(None);
        self.timeline_range = None;
        self.sql_source_focus = None;
        self.data_source_filter = None;
        self.path_start = None;
        self.path_end = None;
        self.path_timeline_range = None;
        self.connections_for_selected = false;
        self.clear_path_result();
        self.invalidate_network_groups();
        self.status = format!("CHART OPENED Â· {}", self.case.active_chart_title);
    }

    fn delete_chart(&mut self, chart_id: Uuid) {
        if chart_id == self.case.active_chart_id {
            let Some(next_chart_id) = self.case.chart_tabs.last().map(|chart| chart.id) else {
                self.status = "A CASE MUST KEEP AT LEAST ONE CHART".into();
                return;
            };
            self.switch_chart(next_chart_id);
            self.case.chart_tabs.retain(|chart| chart.id != chart_id);
        } else {
            let original_count = self.case.chart_tabs.len();
            self.case.chart_tabs.retain(|chart| chart.id != chart_id);
            if self.case.chart_tabs.len() == original_count {
                self.status = "CHART TAB NO LONGER EXISTS".into();
                return;
            }
        }
        self.status = "CHART DELETED Â· SAVE CASE TO KEEP THE CHANGE".into();
    }

    fn create_chart(&mut self, copy_selection: bool) {
        let selected_link_index = self
            .selected_link
            .filter(|index| self.case.links.get(*index).is_some());
        let selected_link = self
            .selected_link
            .and_then(|index| self.case.links.get(index))
            .cloned();
        let selected_chart_label = self
            .selected_chart_label
            .and_then(|label_id| self.case.labels.iter().find(|label| label.id == label_id))
            .filter(|_| copy_selection)
            .cloned();
        let copy_entity_selection = self.page == WorkspacePage::Chart
            && self
                .selected
                .is_some_and(|id| self.selected_entities.contains(&id));
        let selected_entities: HashSet<Uuid> = if copy_selection {
            let valid_entity_ids: HashSet<Uuid> =
                self.case.entities.iter().map(|entity| entity.id).collect();
            let mut ids: HashSet<Uuid> = if copy_entity_selection {
                self.selected_entities
                    .intersection(&valid_entity_ids)
                    .copied()
                    .collect()
            } else {
                self.selected
                    .filter(|id| valid_entity_ids.contains(id))
                    .into_iter()
                    .collect()
            };
            if let Some(link) = &selected_link {
                ids.insert(link.from);
                ids.insert(link.to);
            }
            ids
        } else {
            HashSet::new()
        };
        if copy_selection && selected_entities.is_empty() && selected_chart_label.is_none() {
            self.status = "SELECT CHART ITEMS TO COPY".into();
            return;
        }
        let copied_labels = selected_chart_label.into_iter().collect::<Vec<_>>();
        let (entities, links) = if copy_selection {
            let entities = self
                .case
                .entities
                .iter()
                .filter(|entity| selected_entities.contains(&entity.id))
                .cloned()
                .collect::<Vec<_>>();
            let links = self
                .case
                .links
                .iter()
                .enumerate()
                .filter(|(index, link)| {
                    selected_link_index == Some(*index)
                        || (copy_entity_selection
                            && selected_entities.contains(&link.from)
                            && selected_entities.contains(&link.to))
                })
                .map(|(_, link)| link.clone())
                .collect::<Vec<_>>();
            (entities, links)
        } else {
            (Vec::new(), Vec::new())
        };
        let old_title = self.case.active_chart_title.clone();
        self.sync_active_chart_viewport();
        self.case.chart_tabs.push(ChartDocument {
            id: self.case.active_chart_id,
            title: old_title,
            zoom: self.chart_zoom,
            pan: [self.chart_pan.x, self.chart_pan.y],
            coordinate_bounds: self.case.chart_coordinate_bounds,
            entities: std::mem::take(&mut self.case.entities),
            links: std::mem::take(&mut self.case.links),
            labels: std::mem::take(&mut self.case.labels),
            template_id: self.case.active_chart_template,
        });
        let inherited_template = self.case.active_chart_template;
        self.case.active_chart_id = Uuid::new_v4();
        self.case.chart_coordinate_bounds = None;
        self.case.active_chart_template = inherited_template;
        self.case.active_chart_title = format!("Chart {}", self.case.chart_tabs.len() + 1);
        self.case.active_chart_zoom = default_chart_zoom();
        self.case.active_chart_pan = [0.0, 0.0];
        self.case.entities = entities;
        self.case.links = links;
        self.case.labels = copied_labels;
        self.page = WorkspacePage::Chart;
        self.show_timeline = false;
        self.reset_chart_creation_drafts();
        self.clear_chart_entity_selection();
        self.selected_link = None;
        self.chart_zoom = default_chart_zoom();
        self.chart_pan = egui::Vec2::ZERO;
        self.chart_focus = None;
        self.chart_focus_link = None;
        self.chart_fit_entities = None;
        self.chart_fit_path = None;
        self.set_chart_focus_group(None);
        self.timeline_range = None;
        self.sql_source_focus = None;
        self.data_source_filter = None;
        self.path_start = None;
        self.path_end = None;
        self.path_timeline_range = None;
        self.connections_for_selected = false;
        self.clear_path_result();
        self.invalidate_network_groups();
        self.status = if copy_selection {
            format!("COPIED SELECTION TO {}", self.case.active_chart_title)
        } else {
            format!("NEW CHART Â· {}", self.case.active_chart_title)
        };
    }

    fn duplicate_active_chart(&mut self) {
        let source_title = self.case.active_chart_title.clone();
        let copied_entities = self.case.entities.clone();
        let copied_links = self.case.links.clone();
        let copied_labels = self.case.labels.clone();
        let copied_coordinate_bounds = self.case.chart_coordinate_bounds;
        let base_title = format!("{source_title} copy");
        let mut duplicate_title = base_title.clone();
        let mut suffix = 2usize;
        while duplicate_title.eq_ignore_ascii_case(&self.case.active_chart_title)
            || self
                .case
                .chart_tabs
                .iter()
                .any(|chart| chart.title.eq_ignore_ascii_case(&duplicate_title))
        {
            duplicate_title = format!("{base_title} {suffix}");
            suffix += 1;
        }

        self.sync_active_chart_viewport();
        self.case.chart_tabs.push(ChartDocument {
            id: self.case.active_chart_id,
            title: std::mem::replace(&mut self.case.active_chart_title, duplicate_title.clone()),
            zoom: self.chart_zoom,
            pan: [self.chart_pan.x, self.chart_pan.y],
            coordinate_bounds: copied_coordinate_bounds,
            entities: std::mem::take(&mut self.case.entities),
            links: std::mem::take(&mut self.case.links),
            labels: std::mem::take(&mut self.case.labels),
            template_id: self.case.active_chart_template,
        });
        let inherited_template = self.case.active_chart_template;
        self.case.active_chart_id = Uuid::new_v4();
        self.case.chart_coordinate_bounds = copied_coordinate_bounds;
        self.case.active_chart_template = inherited_template;
        self.case.entities = copied_entities;
        self.case.links = copied_links;
        self.case.labels = copied_labels;
        self.page = WorkspacePage::Chart;
        self.show_timeline = false;
        self.reset_chart_creation_drafts();
        self.clear_chart_entity_selection();
        self.selected_link = None;
        self.chart_focus = None;
        self.chart_focus_link = None;
        self.chart_fit_entities = None;
        self.chart_fit_path = None;
        self.set_chart_focus_group(None);
        self.timeline_range = None;
        self.sql_source_focus = None;
        self.data_source_filter = None;
        self.path_start = None;
        self.path_end = None;
        self.path_timeline_range = None;
        self.connections_for_selected = false;
        self.clear_path_result();
        self.invalidate_network_groups();
        self.status =
            format!("CHART DUPLICATED Â· {duplicate_title} Â· SAVE CASE TO KEEP THE CHANGE");
    }

    fn reset_case_transient_analysis(&mut self) {
        self.proximity_analysis_snapshot = None;
        self.proximity_analysis_worker = None;
        if let Some(cancel) = &self.import_inspection_cancel {
            cancel.store(true, Ordering::Relaxed);
        }
        self.import_headers.clear();
        self.import_preview.clear();
        self.import_record_count = 0;
        self.import_inspection_worker = None;
        self.pending_import_design_source = None;
        self.import_inspection_cancel = None;
        self.import_inspection_progress = None;
        self.anx_import_worker = None;
        self.xslt_import_worker = None;
        self.import_column_mapping = ImportColumnMapping::default();
        self.import_spec_name.clear();
        self.selected_import_spec = None;
        self.show_import_wizard = false;

        self.sql_cleared_parameter_draft = None;
        self.sql_validation_preview = None;
        self.sql_skipped_endpoints.clear();
        self.sql_validation_preview_regressions_only = false;
        self.sql_schema_templates.clear();
        self.sql_schema_objects.clear();
        self.sql_schema_object_fingerprints.clear();
        self.sql_schema_filter.clear();
        self.sql_schema_template_index = 0;
        self.sql_schema_template_source = None;
        self.sql_schema_worker = None;
        self.sql_schema_request = None;
        self.sql_plan_worker = None;
        self.sql_plan_result = None;
        self.automation_job_chart_id = self.case.active_chart_id;
        self.automation_repair_context = None;
        self.reset_automation_schedule_controls();
    }

    fn reset_automation_schedule_controls(&mut self) {
        self.automation_schedule = "hourly".into();
        self.automation_schedule_time = "00:00".into();
        self.automation_schedule_weekday = 1;
        self.automation_schedule_month_day = 1;
        self.automation_schedule_message = None;
        self.automation_schedule_target_path = None;
    }

    fn add_entity_with_type(&mut self, kind: &str) {
        let template_style = self
            .case
            .active_chart_template
            .and_then(|template_id| {
                self.case
                    .chart_templates
                    .iter()
                    .find(|template| template.id == template_id)
            })
            .and_then(|template| {
                template
                    .entity_styles
                    .iter()
                    .find(|style| style.kind.eq_ignore_ascii_case(kind))
            });
        let item = Entity {
            id: Uuid::new_v4(),
            name: "New entity".into(),
            kind: kind.into(),
            representation: template_style
                .map(|style| style.representation)
                .unwrap_or(EntityRepresentation::Icon),
            detail: String::new(),
            attributes: Vec::new(),
            sql_attribute_values: Vec::new(),
            sql_attribute_baselines: Vec::new(),
            aliases: Vec::new(),
            external_ids: Vec::new(),
            merged_records: Vec::new(),
            x: 0.5,
            y: 0.5,
            position_locked: false,
            color: template_style
                .map(|style| style.color)
                .unwrap_or([55, 128, 162]),
        };
        self.select_chart_entity(item.id, false);
        self.case.entities.push(item);
        self.duplicate_candidates.clear();
        self.invalidate_network_groups();
    }

    fn save_chart_template(&mut self) {
        let mut entity_styles = Vec::new();
        for entity in &self.case.entities {
            if entity.kind.trim().is_empty()
                || entity_styles
                    .iter()
                    .any(|style: &ChartTemplateEntityStyle| {
                        style.kind.eq_ignore_ascii_case(entity.kind.trim())
                    })
            {
                continue;
            }
            entity_styles.push(ChartTemplateEntityStyle {
                kind: entity.kind.trim().chars().take(128).collect(),
                representation: entity.representation,
                color: entity.color,
            });
            if entity_styles.len() == 64 {
                break;
            }
        }
        let mut relationship_types = Vec::new();
        for link in &self.case.links {
            let label = link.label.trim();
            if !label.is_empty()
                && !relationship_types
                    .iter()
                    .any(|known: &String| known.eq_ignore_ascii_case(label))
            {
                relationship_types.push(label.chars().take(128).collect());
            }
            if relationship_types.len() == 64 {
                break;
            }
        }
        let mut conditional_rules = Vec::new();
        for entry in self
            .case
            .labels
            .iter()
            .filter(|label| label.is_legend)
            .flat_map(|label| &label.legend_entries)
        {
            let has_attribute_class = entry
                .attribute_class
                .as_deref()
                .is_some_and(|attribute_class| !attribute_class.trim().is_empty());
            if entry.conditional_color
                && entry.symbol.is_attribute()
                && has_attribute_class
                && !conditional_rules.contains(entry)
            {
                conditional_rules.push(entry.clone());
            }
        }
        let conditional_rules_truncated =
            conditional_rules.len() > MAX_CHART_TEMPLATE_CONDITIONAL_RULES;
        conditional_rules.truncate(MAX_CHART_TEMPLATE_CONDITIONAL_RULES);
        if entity_styles.is_empty() && relationship_types.is_empty() && conditional_rules.is_empty()
        {
            self.status =
                "ADD A TYPED ITEM OR CONDITIONAL RULE BEFORE SAVING A CHART TEMPLATE".into();
            return;
        }
        let name: String = self
            .case
            .active_chart_title
            .trim()
            .chars()
            .take(64)
            .collect();
        if name.is_empty() {
            self.status = "CHART TEMPLATE NEEDS A NAME".into();
            return;
        }
        if let Some(existing) = self
            .case
            .chart_templates
            .iter_mut()
            .find(|template| template.name.eq_ignore_ascii_case(&name))
        {
            existing.entity_styles = entity_styles;
            existing.relationship_types = relationship_types;
            existing.conditional_rules = conditional_rules;
            existing.conditional_rules_truncated = conditional_rules_truncated;
            self.case.active_chart_template = Some(existing.id);
            let status = chart_template_saved_status(
                "UPDATED",
                &name,
                existing.conditional_rules.len(),
                existing.conditional_rules_truncated,
            );
            self.status = status;
            self.invalidate_network_groups();
            return;
        }
        if self.case.chart_templates.len() >= 32 {
            self.status = "CASE TEMPLATE LIMIT REACHED Â· REMOVE A TEMPLATE BEFORE SAVING".into();
            return;
        }
        let template = ChartTemplate {
            id: Uuid::new_v4(),
            name: name.clone(),
            entity_styles,
            relationship_types,
            conditional_rules,
            conditional_rules_truncated,
        };
        let status = chart_template_saved_status(
            "SAVED",
            &name,
            template.conditional_rules.len(),
            template.conditional_rules_truncated,
        );
        self.case.active_chart_template = Some(template.id);
        self.case.chart_templates.push(template);
        self.status = status;
        self.invalidate_network_groups();
    }

    fn apply_chart_template(&mut self, template_id: Uuid) {
        let Some(template) = self
            .case
            .chart_templates
            .iter()
            .find(|template| template.id == template_id)
            .cloned()
        else {
            self.status = "CHART TEMPLATE NO LONGER EXISTS".into();
            return;
        };
        for entity in &mut self.case.entities {
            if let Some(style) = template
                .entity_styles
                .iter()
                .find(|style| style.kind.eq_ignore_ascii_case(&entity.kind))
            {
                entity.representation = style.representation;
                entity.color = style.color;
            }
        }
        self.case
            .labels
            .retain(|label| label.template_rules_for.is_none());
        let rule_chunks = template
            .conditional_rules
            .chunks(MAX_CHART_LEGEND_ENTRIES)
            .collect::<Vec<_>>();
        for (chunk_index, rules) in rule_chunks.iter().enumerate() {
            let truncated =
                template.conditional_rules_truncated && chunk_index + 1 == rule_chunks.len();
            let [x, y] = chart_legend_initial_position(&self.case, rules, truncated);
            self.case.labels.push(ChartLabel {
                id: Uuid::new_v4(),
                text: if rule_chunks.len() == 1 {
                    format!("{} Â· Rules", template.name)
                } else {
                    format!(
                        "{} Â· Rules {}/{}",
                        template.name,
                        chunk_index + 1,
                        rule_chunks.len()
                    )
                },
                x,
                y,
                font_size: 12.0,
                color: default_chart_label_color(),
                is_legend: true,
                legend_entries: rules.to_vec(),
                legend_entries_truncated: truncated,
                template_rules_for: Some(template_id),
            });
        }
        self.case.active_chart_template = Some(template_id);
        self.invalidate_network_groups();
        self.status = format!(
            "CHART TEMPLATE APPLIED Â· {} Â· {} CONDITIONAL RULES ACTIVE{}",
            template.name,
            template.conditional_rules.len(),
            if template.conditional_rules_truncated {
                " Â· SAVED RULE LIMIT REACHED"
            } else {
                ""
            }
        );
    }

    fn delete_chart_template(&mut self, template_id: Uuid) {
        let Some(template) = self
            .case
            .chart_templates
            .iter()
            .find(|template| template.id == template_id)
            .map(|template| template.name.clone())
        else {
            return;
        };
        self.case
            .chart_templates
            .retain(|template| template.id != template_id);
        self.case
            .labels
            .retain(|label| label.template_rules_for != Some(template_id));
        if self.case.active_chart_template == Some(template_id) {
            self.case.active_chart_template = None;
        }
        for chart in &mut self.case.chart_tabs {
            if chart.template_id == Some(template_id) {
                chart.template_id = None;
            }
            chart
                .labels
                .retain(|label| label.template_rules_for != Some(template_id));
        }
        self.invalidate_network_groups();
        self.status = format!("CHART TEMPLATE DELETED Â· {template}");
    }

    fn invalidate_chart_entity_position_cache(&mut self) {
        self.chart_coordinate_cache = None;
        self.chart_entity_position_cache = None;
        if let Some(worker) = self.chart_entity_position_worker.take() {
            worker.cancel.store(true, Ordering::Release);
        }
        if let Some(worker) = self.dense_entity_overview_worker.take() {
            worker.cancel.store(true, Ordering::Release);
        }
    }

    fn cached_chart_coordinate_map(&mut self) -> ChartCoordinateMap {
        let chart_id = self.case.active_chart_id;
        if let Some((_, coordinates)) = self
            .chart_coordinate_cache
            .as_ref()
            .filter(|(cached_chart_id, _)| *cached_chart_id == chart_id)
        {
            return *coordinates;
        }
        let coordinates = ChartCoordinateMap::for_case(&self.case);
        self.chart_coordinate_cache = Some((chart_id, coordinates));
        coordinates
    }

    fn invalidate_network_groups(&mut self) {
        self.mark_case_modified();
        self.most_connected_graph_revision = self.most_connected_graph_revision.wrapping_add(1);
        self.proximity_analysis_snapshot = None;
        self.chart_entity_index_cache = None;
        self.chart_entity_order_cache = None;
        self.chart_entity_order_snapshot = None;
        if let Some(worker) = self.chart_entity_order_worker.take() {
            worker.cancel.store(true, Ordering::Release);
        }
        self.invalidate_chart_entity_position_cache();
        self.chart_relationship_type_cache = None;
        self.chart_relationship_type_build = None;
        self.chart_creation_options_build = None;
        self.path_entity_candidate_cache = None;
        self.most_connected_analysis_snapshot = None;
        if let Some(worker) = self.most_connected_analysis_worker.take() {
            worker.cancel.store(true, Ordering::Release);
        }
        self.most_connected_analysis_cache = None;
        self.timeline_domain_cache = None;
        self.timeline_event_cache = None;
        self.timeline_active_entity_cache = None;
        self.chart_creation_options_cache = None;
        self.theme_line_event_cache = None;
        self.focused_route_cache = None;
        self.connections_table_cache = None;
        if let Some(worker) = self.connections_table_worker.take() {
            worker.cancel.store(true, Ordering::Release);
        }
        self.connections_table_snapshot = None;
        self.connected_entity_counts_cache = None;
        self.linked_entity_panel_cache = None;
        self.selected_item_linked_records_cache = None;
        self.linked_entity_rows_progress = None;
        if let Some(worker) = self.linked_entity_rows_worker.take() {
            worker.cancel.store(true, Ordering::Release);
        }
        self.proximity_entity_names_cache = None;
        self.bridge_incident_records_cache = None;
        self.path_pair_records_cache = None;
        self.network_groups = None;
        self.community_analysis = None;
        self.topology_portal_route_selection.clear();
        self.community_graph_edge_offset = 0;
        self.chart_topology_focus = None;
        self.topology_focus_min_level = None;
        self.topology_focus_render_data = None;
        self.topology_focus_worker = None;
        self.community_analysis_worker = None;
        self.selected_community_interaction = None;
        self.network_bridges = None;
        self.network_proximity_analysis = None;
        self.selected_proximity_group = None;
        self.selected_proximity_interaction = None;
        self.analysis_method_card = None;
        self.set_chart_focus_group(None);
        self.clear_path_result();
    }

    fn cached_timeline_date_data(
        &mut self,
    ) -> (Option<(i64, i64)>, std::sync::Arc<Vec<Option<i64>>>) {
        let key = (
            self.case.active_chart_id,
            self.most_connected_graph_revision,
        );
        if let Some(cache) = self.timeline_domain_cache.as_ref()
            && (cache.chart_id, cache.graph_revision) == key
        {
            return (cache.domain, std::sync::Arc::clone(&cache.ordinals));
        }
        let mut first_link_by_ordinal = HashMap::new();
        let ordinals = std::sync::Arc::new(
            self.case
                .links
                .iter()
                .enumerate()
                .map(|(index, link)| {
                    let ordinal = parse_iso_date_ordinal(&link.date);
                    if let Some(ordinal) = ordinal {
                        first_link_by_ordinal.entry(ordinal).or_insert(index);
                    }
                    ordinal
                })
                .collect::<Vec<_>>(),
        );
        let domain = timeline_ordinal_domain(&ordinals);
        self.timeline_domain_cache = Some(TimelineDateCache {
            chart_id: key.0,
            graph_revision: key.1,
            domain,
            ordinals: std::sync::Arc::clone(&ordinals),
            first_link_by_ordinal,
        });
        (domain, ordinals)
    }

    fn cached_timeline_date_text(&self, ordinal: i64) -> Option<&str> {
        let link_index = *self
            .timeline_domain_cache
            .as_ref()?
            .first_link_by_ordinal
            .get(&ordinal)?;
        self.case
            .links
            .get(link_index)
            .map(|link| link.date.as_str())
    }

    fn cached_timeline_buckets(
        &mut self,
        rect: egui::Rect,
        selected: Option<usize>,
    ) -> Vec<TimelineEventBucket> {
        let (domain, ordinals) = self.cached_timeline_date_data();
        let rect_key = [
            rect.min.x.to_bits(),
            rect.min.y.to_bits(),
            rect.width().to_bits(),
            rect.height().to_bits(),
        ];
        let key = (
            self.case.active_chart_id,
            self.most_connected_graph_revision,
            rect_key,
        );
        let mut buckets = if let Some((chart_id, revision, cached_rect, buckets)) =
            self.timeline_event_cache.as_ref()
            && (*chart_id, *revision, *cached_rect) == key
        {
            buckets.clone()
        } else {
            let buckets = timeline_event_buckets(&self.case.links, &ordinals, rect, None, domain);
            self.timeline_event_cache = Some((key.0, key.1, key.2, buckets.clone()));
            buckets
        };
        if let Some(index) = selected
            && self.case.links.get(index).is_some()
            && let Some(domain) = domain
            && let Some(date) = ordinals.get(index).copied().flatten()
            && let Some(x) = timeline_date_x(Some(domain), rect, date)
        {
            let column = ((x - rect.left() - 25.0).round() as isize).max(0) as usize;
            if let Some(bucket) = buckets.iter_mut().find(|bucket| {
                ((bucket.point.x - rect.left() - 25.0).round() as isize).max(0) as usize == column
            }) {
                bucket.selected_index = Some(index);
                bucket.selected_point = Some(egui::pos2(x, rect.center().y + 5.0));
            }
        }
        buckets
    }

    #[cfg(test)]
    fn cached_theme_line_events(&mut self) -> Arc<HashMap<Uuid, Vec<Uuid>>> {
        self.cached_theme_line_render_data().1
    }

    fn cached_theme_line_render_data(
        &mut self,
    ) -> (Arc<Vec<usize>>, Arc<HashMap<Uuid, Vec<Uuid>>>) {
        let chart_id = self.case.active_chart_id;
        let graph_revision = self.most_connected_graph_revision;
        if let Some(cache) = self.theme_line_event_cache.as_ref()
            && cache.chart_id == chart_id
            && cache.graph_revision == graph_revision
        {
            return (
                Arc::clone(&cache.theme_line_entity_indices),
                Arc::clone(&cache.events_by_theme),
            );
        }

        let (_, events_by_theme) =
            theme_line_event_assignments(&self.case.entities, &self.case.links);
        let theme_line_entity_indices = Arc::new(
            self.case
                .entities
                .iter()
                .enumerate()
                .filter_map(|(index, entity)| {
                    (entity.representation == EntityRepresentation::ThemeLine).then_some(index)
                })
                .collect(),
        );
        let events_by_theme = Arc::new(events_by_theme);
        self.theme_line_event_cache = Some(ThemeLineEventCache {
            chart_id,
            graph_revision,
            theme_line_entity_indices: Arc::clone(&theme_line_entity_indices),
            events_by_theme: Arc::clone(&events_by_theme),
        });
        (theme_line_entity_indices, events_by_theme)
    }

    fn cached_focused_route_indices(
        &mut self,
        path_link_indices: &HashSet<usize>,
    ) -> Arc<Vec<usize>> {
        let chart_id = self.case.active_chart_id;
        let graph_revision = self.most_connected_graph_revision;
        if let Some(cache) = self.focused_route_cache.as_ref()
            && cache.chart_id == chart_id
            && cache.graph_revision == graph_revision
            && cache.path_link_indices == *path_link_indices
            && cache.source_focus.as_deref() == self.sql_source_focus.as_deref()
            && cache.focus_group_revision == self.chart_focus_group_revision
        {
            return Arc::clone(&cache.route_indices);
        }

        let source_focus = self.sql_source_focus.clone();
        let focus_group = self.chart_focus_group.as_ref();
        let route_indices =
            if path_link_indices.is_empty() && source_focus.is_none() && focus_group.is_none() {
                Vec::new()
            } else if path_link_indices.is_empty()
                && source_focus.is_none()
                && self.chart_focus_group_covers_chart
            {
                // When the group is the entire chart, every renderable route is
                // focused already; the deterministic base sample is equivalent.
                Vec::new()
            } else {
                self.case
                    .links
                    .iter()
                    .enumerate()
                    .filter_map(|(index, link)| {
                        (path_link_indices.contains(&index)
                            || link_matches_source_focus(
                                source_focus.as_deref(),
                                link.ingest_source.as_deref(),
                            )
                            || focus_group.as_ref().is_some_and(|group| {
                                group.contains(&link.from) && group.contains(&link.to)
                            }))
                        .then_some(index)
                    })
                    .collect()
            };
        let route_indices = Arc::new(route_indices);
        self.focused_route_cache = Some(FocusedRouteCache {
            chart_id,
            graph_revision,
            path_link_indices: path_link_indices.clone(),
            source_focus,
            focus_group_revision: self.chart_focus_group_revision,
            route_indices: Arc::clone(&route_indices),
        });
        route_indices
    }

    fn cached_chart_entity_positions(
        &mut self,
        rect: egui::Rect,
        zoom: f32,
        pan: egui::Vec2,
        coordinates: ChartCoordinateMap,
        included_link_indices: &[usize],
    ) -> (Arc<HashMap<Uuid, egui::Pos2>>, Arc<Vec<f32>>) {
        let chart_id = self.case.active_chart_id;
        let graph_revision = self.most_connected_graph_revision;
        if let Some(cache) = self.chart_entity_position_cache.as_ref()
            && cache.chart_id == chart_id
            && cache.graph_revision == graph_revision
            && cache.viewport == rect
            && cache.zoom == zoom
            && cache.pan == pan
            && cache.coordinates.min == coordinates.min
            && cache.coordinates.max == coordinates.max
            && cache.coordinates.identity == coordinates.identity
            && cache.included_link_indices == included_link_indices
        {
            return (Arc::clone(&cache.positions), Arc::clone(&cache.route_lanes));
        }

        let positions = chart_entity_positions_for_case(&self.case, rect, zoom, pan, coordinates);
        let visible_entity_indices = Arc::new(chart_visible_entity_paint_indices(
            &self.case, &positions, rect, zoom,
        ));
        let route_lanes = Arc::new(chart_route_lanes_with_positions(
            &self.case,
            &positions,
            included_link_indices,
        ));
        self.chart_entity_position_cache = Some(ChartEntityPositionCache {
            chart_id,
            graph_revision,
            viewport: rect,
            zoom,
            pan,
            coordinates,
            included_link_indices: included_link_indices.to_vec(),
            positions: Arc::new(positions),
            visible_entity_indices,
            route_lanes: Arc::clone(&route_lanes),
            dense_overview: None,
        });
        let cache = self
            .chart_entity_position_cache
            .as_ref()
            .expect("chart positions and routes were just cached");
        (Arc::clone(&cache.positions), route_lanes)
    }

    fn cached_or_request_dense_chart_entity_positions(
        &mut self,
        context: &egui::Context,
        rect: egui::Rect,
        zoom: f32,
        pan: egui::Vec2,
        coordinates: ChartCoordinateMap,
        included_link_indices: &[usize],
    ) -> Option<(Arc<HashMap<Uuid, egui::Pos2>>, Arc<Vec<f32>>)> {
        let key = ChartEntityPositionWorkerKey {
            chart_id: self.case.active_chart_id,
            graph_revision: self.most_connected_graph_revision,
            viewport: rect,
            zoom,
            pan,
            coordinates,
            included_link_indices: included_link_indices.to_vec(),
        };
        if let Some(cache) = self.chart_entity_position_cache.as_ref()
            && cache.chart_id == key.chart_id
            && cache.graph_revision == key.graph_revision
            && cache.viewport == key.viewport
            && cache.zoom == key.zoom
            && cache.pan == key.pan
            && cache.coordinates.min == key.coordinates.min
            && cache.coordinates.max == key.coordinates.max
            && cache.coordinates.identity == key.coordinates.identity
            && cache.included_link_indices == key.included_link_indices
        {
            return Some((Arc::clone(&cache.positions), Arc::clone(&cache.route_lanes)));
        }

        if self
            .chart_entity_position_worker
            .as_ref()
            .is_some_and(|worker| worker.key != key)
        {
            if let Some(worker) = self.chart_entity_position_worker.take() {
                worker.cancel.store(true, Ordering::Release);
            }
        }

        let completed = self
            .chart_entity_position_worker
            .as_ref()
            .map(|worker| worker.receiver.try_recv());
        match completed {
            Some(Ok(result)) => {
                self.chart_entity_position_worker = None;
                if result.key == key {
                    let positions = Arc::new(result.positions);
                    self.chart_entity_index_cache = Some((
                        key.chart_id,
                        key.graph_revision,
                        Arc::new(result.entity_indices),
                    ));
                    let visible_entity_indices = Arc::new(result.visible_entity_indices);
                    let dense_overview =
                        result
                            .dense_overview
                            .and_then(|(selected, focus_group, overview)| {
                                ((selected == self.selected)
                                    && (focus_group == self.chart_focus_group))
                                    .then(|| DenseEntityOverviewCache {
                                        selected_entity: selected,
                                        focus_group_revision: self.chart_focus_group_revision,
                                        overview: Arc::new(overview),
                                    })
                            });
                    let route_lanes = Arc::new(chart_route_lanes_with_positions(
                        &self.case,
                        &positions,
                        included_link_indices,
                    ));
                    self.chart_entity_position_cache = Some(ChartEntityPositionCache {
                        chart_id: key.chart_id,
                        graph_revision: key.graph_revision,
                        viewport: key.viewport,
                        zoom: key.zoom,
                        pan: key.pan,
                        coordinates: key.coordinates,
                        included_link_indices: key.included_link_indices,
                        positions: Arc::clone(&positions),
                        visible_entity_indices,
                        route_lanes: Arc::clone(&route_lanes),
                        dense_overview,
                    });
                    return Some((positions, route_lanes));
                }
            }
            Some(Err(mpsc::TryRecvError::Disconnected)) => {
                self.chart_entity_position_worker = None;
            }
            Some(Err(mpsc::TryRecvError::Empty)) | None => {}
        }

        if self.chart_entity_position_worker.is_none() {
            let entities = self
                .case
                .entities
                .iter()
                .map(|entity| (entity.id, entity.x, entity.y, entity.attributes.len()))
                .collect::<Vec<_>>();
            let selected = self.selected;
            let focus_group = self.chart_focus_group.clone();
            let worker_key = key.clone();
            let (sender, receiver) = mpsc::channel();
            let cancel = Arc::new(AtomicBool::new(false));
            let worker_cancel = Arc::clone(&cancel);
            let worker_started = std::thread::Builder::new()
                .name("chart-entity-positions".into())
                .spawn(move || {
                    let transform = ChartTransform::with_coordinates(
                        worker_key.viewport,
                        worker_key.zoom,
                        worker_key.pan,
                        worker_key.coordinates,
                    );
                    let mut positions = HashMap::with_capacity(entities.len());
                    let mut entity_indices = HashMap::with_capacity(entities.len());
                    for (index, (id, x, y, _)) in entities.iter().enumerate() {
                        if index % 512 == 0 && worker_cancel.load(Ordering::Acquire) {
                            return;
                        }
                        if index > 0 && index % 4_096 == 0 {
                            thread::yield_now();
                        }
                        positions.insert(*id, transform.normalized_to_screen(*x, *y));
                        entity_indices.insert(*id, index);
                    }
                    if !worker_cancel.load(Ordering::Acquire) {
                        let visible_entity_indices =
                            chart_visible_entity_paint_indices_from_entities(
                                entities.iter().enumerate().map(
                                    |(index, (id, _, _, attribute_count))| {
                                        (index, *id, *attribute_count)
                                    },
                                ),
                                &positions,
                                worker_key.viewport,
                                worker_key.zoom,
                            );
                        let dense_overview =
                            (entities.len() > DENSE_CHART_ENTITY_LIMIT).then(|| {
                                let individually_painted =
                                    selected.into_iter().collect::<HashSet<_>>();
                                let overview = chart_dense_entity_overview_from_positions(
                                    visible_entity_indices.iter().filter_map(|&index| {
                                        entities.get(index).map(|(id, _, _, _)| (index, *id))
                                    }),
                                    &positions,
                                    worker_key.viewport,
                                    &individually_painted,
                                    focus_group.as_ref(),
                                    None,
                                    None,
                                    0,
                                );
                                (selected, focus_group, overview)
                            });
                        let _ = sender.send(ChartEntityPositionWorkerResult {
                            key: worker_key,
                            positions,
                            entity_indices,
                            visible_entity_indices,
                            dense_overview,
                        });
                    }
                });
            if worker_started.is_ok() {
                self.chart_entity_position_worker = Some(ChartEntityPositionWorker {
                    key,
                    cancel,
                    receiver,
                });
            } else {
                return Some(self.cached_chart_entity_positions(
                    rect,
                    zoom,
                    pan,
                    coordinates,
                    included_link_indices,
                ));
            }
        }

        context.request_repaint_after(Duration::from_millis(16));
        None
    }

    fn set_chart_focus_group(&mut self, focus_group: Option<HashSet<Uuid>>) {
        if self.chart_focus_group != focus_group {
            self.chart_focus_group_covers_chart = focus_group.as_ref().is_some_and(|group| {
                group.len() == self.case.entities.len()
                    && self
                        .case
                        .entities
                        .iter()
                        .all(|entity| group.contains(&entity.id))
            });
            self.chart_focus_group = focus_group;
            self.chart_focus_group_revision = self.chart_focus_group_revision.wrapping_add(1);
        }
        if self
            .chart_focus_group
            .as_ref()
            .is_some_and(|group| group.len() > DENSE_CHART_GROUP_OVERVIEW_LIMIT)
        {
            self.selected_entities.clear();
            self.selected = None;
        }
    }

    fn cached_dense_entity_overview(
        &mut self,
        context: &egui::Context,
        individually_painted_entity: Option<Uuid>,
    ) -> Arc<DenseEntityOverview> {
        let community_analysis = self.community_analysis.clone();
        let community_aware = community_analysis.is_some();
        if let Some(cache) = self.chart_entity_position_cache.as_ref()
            && let Some(overview) = &cache.dense_overview
            && overview.selected_entity == individually_painted_entity
            && overview.focus_group_revision == self.chart_focus_group_revision
            && overview.overview.community_aware == community_aware
        {
            return Arc::clone(&overview.overview);
        }
        let Some(cache) = self.chart_entity_position_cache.as_ref() else {
            return Arc::new(DenseEntityOverview::default());
        };
        let rect = cache.viewport;
        let positions = Arc::clone(&cache.positions);
        let chart_id = cache.chart_id;
        let graph_revision = cache.graph_revision;
        let focus_group_revision = self.chart_focus_group_revision;
        let stale_overview = cache
            .dense_overview
            .as_ref()
            .filter(|overview| overview.overview.community_aware == community_aware)
            .map(|overview| Arc::clone(&overview.overview));
        let focus_group = self.chart_focus_group.clone();

        let worker_matches = self
            .dense_entity_overview_worker
            .as_ref()
            .is_some_and(|worker| {
                worker.chart_id == chart_id
                    && worker.graph_revision == graph_revision
                    && worker.selected_entity == individually_painted_entity
                    && worker.focus_group_revision == focus_group_revision
                    && worker.community_aware == community_aware
                    && Arc::ptr_eq(&worker.positions, &positions)
            });
        if !worker_matches && let Some(worker) = self.dense_entity_overview_worker.take() {
            worker.cancel.store(true, Ordering::Release);
        }
        if worker_matches {
            let completed = self
                .dense_entity_overview_worker
                .as_ref()
                .map(|worker| worker.receiver.try_recv());
            match completed {
                Some(Ok(overview)) => {
                    self.dense_entity_overview_worker = None;
                    let overview = Arc::new(overview);
                    if let Some(cache) = self.chart_entity_position_cache.as_mut() {
                        cache.dense_overview = Some(DenseEntityOverviewCache {
                            selected_entity: individually_painted_entity,
                            focus_group_revision,
                            overview: Arc::clone(&overview),
                        });
                    }
                    return overview;
                }
                Some(Err(mpsc::TryRecvError::Disconnected)) => {
                    self.dense_entity_overview_worker = None;
                }
                Some(Err(mpsc::TryRecvError::Empty)) => {
                    context.request_repaint_after(Duration::from_millis(16));
                    return stale_overview
                        .unwrap_or_else(|| Arc::new(DenseEntityOverview::default()));
                }
                None => {}
            }
        }

        let individually_painted: HashSet<Uuid> = individually_painted_entity.into_iter().collect();
        if self.case.entities.len() > DENSE_CHART_ENTITY_LIMIT {
            let entities = self
                .case
                .entities
                .iter()
                .enumerate()
                .map(|(index, entity)| (index, entity.id))
                .collect::<Vec<_>>();
            let worker_positions = Arc::clone(&positions);
            let worker_focus_group = focus_group.clone();
            let worker_individually_painted = individually_painted.clone();
            let worker_community_by_entity = community_analysis
                .as_ref()
                .map(|analysis| analysis.community_by_entity.clone());
            let worker_proxy_entity_ids = community_analysis
                .as_ref()
                .map(|analysis| analysis.proxy_entity_ids.clone());
            let worker_cross_community_relationship_count =
                community_analysis.as_ref().map_or(0, |analysis| {
                    analysis
                        .interactions
                        .iter()
                        .map(|interaction| interaction.relationship_record_count)
                        .sum()
                });
            let worker_cancel = Arc::new(AtomicBool::new(false));
            let cancel = Arc::clone(&worker_cancel);
            let (sender, receiver) = mpsc::channel();
            let worker_started = std::thread::Builder::new()
                .name("dense-chart-overview".into())
                .spawn(move || {
                    let cancellable_entities = entities
                        .into_iter()
                        .enumerate()
                        .take_while(|(index, _)| {
                            index % 512 != 0 || !cancel.load(Ordering::Acquire)
                        })
                        .map(|(index, entity)| {
                            if index > 0 && index % 2_048 == 0 {
                                thread::yield_now();
                            }
                            entity
                        });
                    let overview = chart_dense_entity_overview_from_positions(
                        cancellable_entities,
                        &worker_positions,
                        rect,
                        &worker_individually_painted,
                        worker_focus_group.as_ref(),
                        worker_community_by_entity.as_ref(),
                        worker_proxy_entity_ids.as_ref(),
                        worker_cross_community_relationship_count,
                    );
                    if !cancel.load(Ordering::Acquire) {
                        let _ = sender.send(overview);
                    }
                });
            if worker_started.is_ok() {
                self.dense_entity_overview_worker = Some(DenseEntityOverviewWorker {
                    chart_id,
                    graph_revision,
                    selected_entity: individually_painted_entity,
                    focus_group_revision,
                    community_aware,
                    positions,
                    cancel: worker_cancel,
                    receiver,
                });
                context.request_repaint_after(Duration::from_millis(16));
                return stale_overview.unwrap_or_else(|| Arc::new(DenseEntityOverview::default()));
            }
        }

        let overview = Arc::new(chart_dense_entity_overview(
            &self.case.entities,
            &positions,
            rect,
            &individually_painted,
            focus_group.as_ref(),
            community_analysis
                .as_ref()
                .map(|analysis| &analysis.community_by_entity),
            community_analysis
                .as_ref()
                .map(|analysis| &analysis.proxy_entity_ids),
            community_analysis.as_ref().map_or(0, |analysis| {
                analysis
                    .interactions
                    .iter()
                    .map(|interaction| interaction.relationship_record_count)
                    .sum()
            }),
        ));
        if let Some(cache) = self.chart_entity_position_cache.as_mut() {
            cache.dense_overview = Some(DenseEntityOverviewCache {
                selected_entity: individually_painted_entity,
                focus_group_revision,
                overview: Arc::clone(&overview),
            });
        }
        overview
    }

    fn chart_entity_at_pointer(
        &self,
        positions: &HashMap<Uuid, egui::Pos2>,
        pointer: egui::Pos2,
        zoom: f32,
        compact_nodes: bool,
    ) -> Option<Uuid> {
        if compact_nodes
            && let Some(cache) = self.chart_entity_position_cache.as_ref()
            && std::ptr::eq(cache.positions.as_ref(), positions)
            && let Some(overview) = cache.dense_overview.as_ref()
        {
            return chart_entity_at_position_with_indices(
                &self.case.entities,
                positions,
                overview.overview.hit_test_indices.iter().rev().copied(),
                pointer,
                zoom,
                true,
            );
        }
        chart_entity_at_position_with_mode(
            &self.case.entities,
            positions,
            pointer,
            zoom,
            compact_nodes,
        )
    }

    #[cfg(test)]
    fn chart_relationship_types(&mut self) -> Arc<Vec<String>> {
        self.chart_relationship_types_step(usize::MAX)
            .expect("unbounded relationship type scan completes in one step")
    }

    fn chart_relationship_types_step(&mut self, link_limit: usize) -> Option<Arc<Vec<String>>> {
        let chart_id = self.case.active_chart_id;
        let graph_revision = self.most_connected_graph_revision;
        let active_template = self.case.active_chart_template;
        if let Some((cached_chart, cached_revision, cached_template, types)) =
            self.chart_relationship_type_cache.as_ref()
            && (*cached_chart, *cached_revision, *cached_template)
                == (chart_id, graph_revision, active_template)
        {
            return Some(Arc::clone(types));
        }

        let default_link_types = [
            "ASSOCIATED WITH",
            "TRANSACTED WITH",
            "CONTACTED",
            "TRAVELED TO",
            "OWNS",
        ];
        let state_is_current = self
            .chart_relationship_type_build
            .as_ref()
            .is_some_and(|state| {
                (state.chart_id, state.graph_revision, state.active_template)
                    == (chart_id, graph_revision, active_template)
            });
        if !state_is_current {
            let mut link_types = Vec::with_capacity(default_link_types.len());
            let mut seen_link_type_hashes = HashMap::new();
            for label in default_link_types {
                push_unique_ascii_case_insensitive(
                    &mut link_types,
                    &mut seen_link_type_hashes,
                    label,
                );
            }
            self.chart_relationship_type_build = Some(ChartRelationshipTypeBuildState {
                chart_id,
                graph_revision,
                active_template,
                next_link: 0,
                link_types,
                seen_link_type_hashes,
                accumulated_work: Duration::ZERO,
                defer_next_batch: false,
            });
        }

        let started = Instant::now();
        let link_count = self.case.links.len();
        let scan_start = self
            .chart_relationship_type_build
            .as_ref()
            .expect("relationship type build state is current")
            .next_link;
        let scan_end = self
            .chart_relationship_type_build
            .as_ref()
            .expect("relationship type build state is current")
            .next_link
            .saturating_add(link_limit)
            .min(link_count);
        let state = self
            .chart_relationship_type_build
            .as_mut()
            .expect("relationship type build state is current");
        for link in &self.case.links[scan_start..scan_end] {
            let label = link.label.trim();
            if !label.is_empty() {
                push_unique_ascii_case_insensitive(
                    &mut state.link_types,
                    &mut state.seen_link_type_hashes,
                    label,
                );
            }
        }
        state.next_link = scan_end;
        state.accumulated_work += started.elapsed();
        record_chart_diagnostic(
            "chart_relationship_type_cache_batch",
            started.elapsed(),
            self.case.entities.len(),
            scan_end.saturating_sub(scan_start),
            state.link_types.len(),
        );
        if scan_end < link_count {
            return None;
        }

        let mut state = self
            .chart_relationship_type_build
            .take()
            .expect("completed relationship type build state is present");
        if let Some(template) = active_template
            .and_then(|id| self.case.chart_templates.iter().find(|item| item.id == id))
        {
            for label in &template.relationship_types {
                push_unique_ascii_case_insensitive(
                    &mut state.link_types,
                    &mut state.seen_link_type_hashes,
                    label,
                );
            }
        }
        state
            .link_types
            .sort_by_cached_key(|label| label.to_ascii_lowercase());
        let link_types = Arc::new(state.link_types);
        record_chart_diagnostic(
            "chart_relationship_type_cache_build",
            state.accumulated_work,
            self.case.entities.len(),
            link_count,
            link_types.len(),
        );
        self.chart_relationship_type_cache = Some((
            chart_id,
            graph_revision,
            active_template,
            Arc::clone(&link_types),
        ));
        Some(link_types)
    }

    #[cfg(test)]
    fn chart_creation_options(&mut self) -> &ChartCreationOptionsCache {
        let _ = self.chart_creation_options_step(usize::MAX);
        self.chart_creation_options_cache
            .as_ref()
            .expect("chart creation options cache was populated")
    }

    fn chart_creation_options_for_ui(&mut self) -> Option<&ChartCreationOptionsCache> {
        let entity_count = self.case.entities.len();
        let link_count = self.case.links.len();
        let entity_limit = if entity_count <= CHART_CREATION_OPTIONS_BATCH_SIZE
            && link_count <= CHART_RELATIONSHIP_TYPE_BATCH_SIZE
        {
            usize::MAX
        } else {
            0
        };
        self.chart_creation_options_step(entity_limit)
    }

    fn chart_creation_options_step(
        &mut self,
        entity_limit: usize,
    ) -> Option<&ChartCreationOptionsCache> {
        let chart_id = self.case.active_chart_id;
        let graph_revision = self.most_connected_graph_revision;
        let cache_is_current = self
            .chart_creation_options_cache
            .as_ref()
            .is_some_and(|cache| {
                cache.chart_id == chart_id && cache.graph_revision == graph_revision
            });
        if cache_is_current {
            return self.chart_creation_options_cache.as_ref();
        }

        let build_is_current = self
            .chart_creation_options_build
            .as_ref()
            .is_some_and(|build| {
                build.chart_id == chart_id && build.graph_revision == graph_revision
            });
        if !build_is_current {
            let entity_types = [
                "PERSON",
                "ORGANIZATION",
                "LOCATION",
                "ACCOUNT",
                "EVENT",
                "VEHICLE",
            ]
            .into_iter()
            .map(str::to_owned)
            .collect::<Vec<_>>();
            let seen_entity_types = entity_types
                .iter()
                .map(|kind| kind.to_ascii_lowercase())
                .collect::<HashSet<_>>();
            self.chart_creation_options_build = Some(ChartCreationOptionsBuildState {
                chart_id,
                graph_revision,
                next_entity: 0,
                entity_types,
                seen_entity_types,
                link_entities: Vec::new(),
                entity_ids: HashSet::new(),
                entity_label_indices: HashMap::new(),
                accumulated_work: Duration::ZERO,
            });
        }

        let started = Instant::now();
        let entity_count = self.case.entities.len();
        let scan_start = self
            .chart_creation_options_build
            .as_ref()
            .expect("chart creation options build state is current")
            .next_entity;
        let scan_end = scan_start.saturating_add(entity_limit).min(entity_count);
        {
            let build = self
                .chart_creation_options_build
                .as_mut()
                .expect("chart creation options build state is current");
            for entity in &self.case.entities[scan_start..scan_end] {
                let kind = entity.kind.trim();
                if !kind.is_empty() && build.seen_entity_types.insert(kind.to_ascii_lowercase()) {
                    build.entity_types.push(kind.to_owned());
                }
                let label = format!("{} Â· {}", entity.name, entity.kind);
                let index = build.link_entities.len();
                build.entity_ids.insert(entity.id);
                build.entity_label_indices.insert(entity.id, index);
                build.link_entities.push(ChartEntityOption {
                    id: entity.id,
                    search_key: label.to_lowercase(),
                    label,
                });
            }
            build.next_entity = scan_end;
            build.accumulated_work += started.elapsed();
        }
        record_chart_diagnostic(
            "chart_creation_options_entity_batch",
            started.elapsed(),
            entity_count,
            self.case.links.len(),
            self.chart_creation_options_build
                .as_ref()
                .map_or(0, |build| build.entity_types.len()),
        );
        let link_types = self.chart_relationship_types_step(entity_limit);
        if scan_end < entity_count || link_types.is_none() {
            return None;
        }

        let mut build = self
            .chart_creation_options_build
            .take()
            .expect("completed chart creation options state is present");
        build
            .entity_types
            .sort_by_key(|kind| kind.to_ascii_lowercase());
        record_chart_diagnostic(
            "chart_creation_options_cache_build",
            build.accumulated_work,
            entity_count,
            self.case.links.len(),
            build.entity_types.len(),
        );
        self.chart_creation_options_cache = Some(ChartCreationOptionsCache {
            chart_id,
            graph_revision,
            entity_types: Arc::new(build.entity_types),
            link_types: link_types.expect("relationship type options completed"),
            link_entities: Arc::new(build.link_entities),
            entity_ids: Arc::new(build.entity_ids),
            entity_label_indices: Arc::new(build.entity_label_indices),
        });
        self.chart_creation_options_cache.as_ref()
    }

    fn connected_entity_counts(&mut self) -> std::sync::Arc<HashMap<Uuid, usize>> {
        let cached = self.connected_entity_counts_cache.as_ref().filter(|cache| {
            cache.chart_id == self.case.active_chart_id
                && cache.graph_revision == self.most_connected_graph_revision
        });
        if let Some(cache) = cached {
            return cache.counts.clone();
        }
        let counts = std::sync::Arc::new(connected_entity_counts(&self.case));
        self.connected_entity_counts_cache = Some(ConnectedEntityCountsCache {
            chart_id: self.case.active_chart_id,
            graph_revision: self.most_connected_graph_revision,
            counts: counts.clone(),
        });
        counts
    }

    #[cfg(test)]
    fn linked_entity_panel_rows(
        &mut self,
        selected_entity: Uuid,
    ) -> std::sync::Arc<LinkedEntityPanelRows> {
        let cached = self.linked_entity_panel_cache.as_ref().filter(|cache| {
            cache.chart_id == self.case.active_chart_id
                && cache.graph_revision == self.most_connected_graph_revision
                && cache.selected_entity == selected_entity
        });
        if let Some(cache) = cached {
            return cache.rows.clone();
        }

        let entity_index_by_id: HashMap<Uuid, usize> = self
            .case
            .entities
            .iter()
            .enumerate()
            .map(|(index, entity)| (entity.id, index))
            .collect();
        let mut linked_record_map: HashMap<Uuid, Vec<(usize, String)>> = HashMap::new();
        for (link_index, link) in self.case.links.iter().enumerate() {
            let neighbor_id = if link.from == selected_entity {
                Some(link.to)
            } else if link.to == selected_entity {
                Some(link.from)
            } else {
                None
            };
            if let Some(neighbor_id) = neighbor_id
                && neighbor_id != selected_entity
                && entity_index_by_id.contains_key(&neighbor_id)
            {
                linked_record_map
                    .entry(neighbor_id)
                    .or_default()
                    .push((link_index, link.label.clone()));
            }
        }
        let mut rows: LinkedEntityPanelRows = linked_record_map
            .into_iter()
            .filter_map(|(entity_id, mut links)| {
                let entity = &self.case.entities[*entity_index_by_id.get(&entity_id)?];
                let relationship_count = links.len();
                links.sort_by_cached_key(|(_, label)| label.to_lowercase());
                links.dedup_by(|left, right| left.1 == right.1);
                Some((
                    entity_id,
                    entity.name.clone(),
                    entity.kind.clone(),
                    relationship_count,
                    links,
                ))
            })
            .collect();
        rows.sort_by(|left, right| {
            left.1
                .to_lowercase()
                .cmp(&right.1.to_lowercase())
                .then_with(|| left.0.cmp(&right.0))
        });
        let rows = std::sync::Arc::new(rows);
        self.linked_entity_panel_cache = Some(LinkedEntityPanelCache {
            chart_id: self.case.active_chart_id,
            graph_revision: self.most_connected_graph_revision,
            selected_entity,
            rows: rows.clone(),
        });
        rows
    }

    #[cfg(test)]
    fn selected_item_linked_records(
        &mut self,
        selected_entity: Uuid,
    ) -> std::sync::Arc<SelectedItemLinkedRows> {
        let cached = self
            .selected_item_linked_records_cache
            .as_ref()
            .filter(|cache| {
                cache.chart_id == self.case.active_chart_id
                    && cache.graph_revision == self.most_connected_graph_revision
                    && cache.selected_entity == selected_entity
            });
        if let Some(cache) = cached {
            return cache.rows.clone();
        }
        let rows = std::sync::Arc::new(linked_entities_for(&self.case, selected_entity));
        self.selected_item_linked_records_cache = Some(SelectedItemLinkedRecordsCache {
            chart_id: self.case.active_chart_id,
            graph_revision: self.most_connected_graph_revision,
            selected_entity,
            rows: rows.clone(),
        });
        rows
    }

    fn linked_entity_rows_ready(&mut self, context: &egui::Context, selected_entity: Uuid) -> bool {
        let key = LinkedEntityRowsBuildKey {
            chart_id: self.case.active_chart_id,
            graph_revision: self.most_connected_graph_revision,
            selected_entity,
        };
        let caches_match = self
            .linked_entity_panel_cache
            .as_ref()
            .is_some_and(|cache| {
                cache.chart_id == key.chart_id
                    && cache.graph_revision == key.graph_revision
                    && cache.selected_entity == key.selected_entity
            })
            && self
                .selected_item_linked_records_cache
                .as_ref()
                .is_some_and(|cache| {
                    cache.chart_id == key.chart_id
                        && cache.graph_revision == key.graph_revision
                        && cache.selected_entity == key.selected_entity
                });
        if caches_match {
            return true;
        }

        if self
            .linked_entity_rows_worker
            .as_ref()
            .is_some_and(|worker| worker.key != key)
            && let Some(worker) = self.linked_entity_rows_worker.take()
        {
            worker.cancel.store(true, Ordering::Release);
        }
        let completed = self
            .linked_entity_rows_worker
            .as_ref()
            .filter(|worker| worker.key == key)
            .map(|worker| worker.receiver.try_recv());
        match completed {
            Some(Ok(result)) if result.key == key => {
                self.linked_entity_rows_worker = None;
                self.linked_entity_panel_cache = Some(LinkedEntityPanelCache {
                    chart_id: key.chart_id,
                    graph_revision: key.graph_revision,
                    selected_entity,
                    rows: Arc::new(result.panel_rows),
                });
                self.selected_item_linked_records_cache = Some(SelectedItemLinkedRecordsCache {
                    chart_id: key.chart_id,
                    graph_revision: key.graph_revision,
                    selected_entity,
                    rows: Arc::new(result.selected_rows),
                });
                return true;
            }
            Some(Ok(_)) | Some(Err(mpsc::TryRecvError::Disconnected)) => {
                self.linked_entity_rows_worker = None;
            }
            Some(Err(mpsc::TryRecvError::Empty)) => {
                context.request_repaint_after(Duration::from_millis(16));
                return false;
            }
            None => {}
        }

        if self
            .linked_entity_rows_progress
            .as_ref()
            .is_none_or(|progress| progress.key != key)
        {
            self.linked_entity_rows_progress = Some(LinkedEntityRowsProgress {
                key: key.clone(),
                next_link: 0,
                links_by_entity: HashMap::new(),
                next_entity: 0,
                entity_details: HashMap::new(),
                last_advanced_frame: None,
            });
        }

        let frame_nr = context.cumulative_pass_nr();
        let started = Instant::now();
        let mut completed_scan = false;
        if let Some(progress) = self.linked_entity_rows_progress.as_mut()
            && progress.last_advanced_frame != Some(frame_nr)
        {
            progress.last_advanced_frame = Some(frame_nr);
            while started.elapsed() < LINKED_ENTITY_SCAN_FRAME_BUDGET {
                if progress.next_link < self.case.links.len() {
                    let start = progress.next_link;
                    let end = (start + LINKED_ENTITY_SCAN_BATCH).min(self.case.links.len());
                    for (offset, link) in self.case.links[start..end].iter().enumerate() {
                        let counterpart = if link.from == selected_entity {
                            Some(link.to)
                        } else if link.to == selected_entity {
                            Some(link.from)
                        } else {
                            None
                        };
                        if let Some(counterpart) = counterpart {
                            progress
                                .links_by_entity
                                .entry(counterpart)
                                .or_default()
                                .push(LinkedEntityRowRecord {
                                    index: start + offset,
                                    date: link.date.clone(),
                                    label: link.label.clone(),
                                    connection_id: link.connection_id.clone(),
                                });
                        }
                    }
                    progress.next_link = end;
                } else if progress.next_entity < self.case.entities.len() {
                    let start = progress.next_entity;
                    let end = (start + LINKED_ENTITY_SCAN_BATCH).min(self.case.entities.len());
                    for entity in &self.case.entities[start..end] {
                        if progress.links_by_entity.contains_key(&entity.id) {
                            progress
                                .entity_details
                                .insert(entity.id, (entity.name.clone(), entity.kind.clone()));
                        }
                    }
                    progress.next_entity = end;
                } else {
                    completed_scan = true;
                    break;
                }
            }
            completed_scan |= progress.next_link == self.case.links.len()
                && progress.next_entity == self.case.entities.len();
        }

        if completed_scan {
            if let Some(progress) = self.linked_entity_rows_progress.take() {
                let worker_key = progress.key;
                let cancel = Arc::new(AtomicBool::new(false));
                let worker_cancel = Arc::clone(&cancel);
                let (sender, receiver) = mpsc::channel();
                let worker_started = std::thread::Builder::new()
                    .name("linked-entity-rows".into())
                    .spawn(move || {
                        if let Some(result) = build_linked_entity_rows_worker_result(
                            worker_key,
                            progress.links_by_entity,
                            progress.entity_details,
                            &worker_cancel,
                        ) {
                            let _ = sender.send(result);
                        }
                    });
                if worker_started.is_ok() {
                    self.linked_entity_rows_worker = Some(LinkedEntityRowsWorker {
                        key,
                        cancel,
                        receiver,
                    });
                }
            }
        }

        context.request_repaint_after(Duration::from_millis(16));
        false
    }

    fn linked_entity_rows_loading_status(&self) -> String {
        if let Some(progress) = self.linked_entity_rows_progress.as_ref() {
            if progress.next_link < self.case.links.len() {
                format!(
                    "SCANNING CONNECTIONS Â· {} / {}",
                    progress.next_link,
                    self.case.links.len()
                )
            } else {
                format!(
                    "INDEXING NEIGHBORS Â· {} / {}",
                    progress.next_entity,
                    self.case.entities.len()
                )
            }
        } else if self.linked_entity_rows_worker.is_some() {
            "SORTING NEIGHBOR DETAILSâ€¦".into()
        } else {
            "PREPARING NEIGHBOR DETAILSâ€¦".into()
        }
    }

    fn cancel_stale_linked_entity_rows_build(&mut self) {
        let key_matches_current = |key: &LinkedEntityRowsBuildKey| {
            key.chart_id == self.case.active_chart_id
                && key.graph_revision == self.most_connected_graph_revision
                && Some(key.selected_entity) == self.selected
        };
        if self
            .linked_entity_rows_progress
            .as_ref()
            .is_some_and(|progress| !key_matches_current(&progress.key))
        {
            self.linked_entity_rows_progress = None;
        }
        if self
            .linked_entity_rows_worker
            .as_ref()
            .is_some_and(|worker| !key_matches_current(&worker.key))
            && let Some(worker) = self.linked_entity_rows_worker.take()
        {
            worker.cancel.store(true, Ordering::Release);
        }
    }

    fn proximity_entity_names(&mut self) -> std::sync::Arc<HashMap<Uuid, (String, String)>> {
        let cached = self.proximity_entity_names_cache.as_ref().filter(|cache| {
            cache.chart_id == self.case.active_chart_id
                && cache.graph_revision == self.most_connected_graph_revision
        });
        if let Some(cache) = cached {
            return cache.names.clone();
        }
        let names: std::sync::Arc<HashMap<Uuid, (String, String)>> = std::sync::Arc::new(
            self.case
                .entities
                .iter()
                .map(|entity| (entity.id, (entity.name.clone(), entity.kind.clone())))
                .collect(),
        );
        self.set_proximity_entity_names(names.clone());
        names
    }

    fn set_proximity_entity_names(
        &mut self,
        names: std::sync::Arc<HashMap<Uuid, (String, String)>>,
    ) {
        self.proximity_entity_names_cache = Some(ProximityEntityNamesCache {
            chart_id: self.case.active_chart_id,
            graph_revision: self.most_connected_graph_revision,
            names,
        });
    }

    fn bridge_incident_record_indices(&mut self, entity_id: Uuid) -> std::sync::Arc<Vec<usize>> {
        let cache_is_current = self
            .bridge_incident_records_cache
            .as_ref()
            .is_some_and(|cache| {
                cache.chart_id == self.case.active_chart_id
                    && cache.graph_revision == self.most_connected_graph_revision
            });
        if !cache_is_current {
            let mut by_entity: HashMap<Uuid, Vec<usize>> = HashMap::new();
            for (index, link) in self.case.links.iter().enumerate() {
                by_entity.entry(link.from).or_default().push(index);
                if link.to != link.from {
                    by_entity.entry(link.to).or_default().push(index);
                }
            }
            self.bridge_incident_records_cache = Some(BridgeIncidentRecordsCache {
                chart_id: self.case.active_chart_id,
                graph_revision: self.most_connected_graph_revision,
                by_entity: by_entity
                    .into_iter()
                    .map(|(id, indices)| (id, std::sync::Arc::new(indices)))
                    .collect(),
            });
        }
        self.bridge_incident_records_cache
            .as_ref()
            .and_then(|cache| cache.by_entity.get(&entity_id))
            .cloned()
            .unwrap_or_else(|| std::sync::Arc::new(Vec::new()))
    }

    fn path_pair_record_indices(
        &mut self,
    ) -> std::sync::Arc<HashMap<(Uuid, Uuid), std::sync::Arc<Vec<usize>>>> {
        let cached = self.path_pair_records_cache.as_ref().filter(|cache| {
            cache.chart_id == self.case.active_chart_id
                && cache.graph_revision == self.most_connected_graph_revision
        });
        if let Some(cache) = cached {
            return cache.records.clone();
        }
        let mut records: HashMap<(Uuid, Uuid), Vec<usize>> = HashMap::new();
        for (index, link) in self.case.links.iter().enumerate() {
            let key = ordered_entity_pair(link.from, link.to);
            records.entry(key).or_default().push(index);
        }
        let records: std::sync::Arc<HashMap<(Uuid, Uuid), std::sync::Arc<Vec<usize>>>> =
            std::sync::Arc::new(
                records
                    .into_iter()
                    .map(|(key, indices)| (key, std::sync::Arc::new(indices)))
                    .collect(),
            );
        self.path_pair_records_cache = Some(PathPairRecordsCache {
            chart_id: self.case.active_chart_id,
            graph_revision: self.most_connected_graph_revision,
            records: records.clone(),
        });
        records
    }

    fn connection_table_cache_key(&self, scoped_entity: Option<Uuid>) -> ConnectionTableCacheKey {
        ConnectionTableCacheKey {
            chart_id: self.case.active_chart_id,
            graph_revision: self.most_connected_graph_revision,
            view: self.link_table_view,
            data_query: self.data_query.clone(),
            data_source_filter: self.data_source_filter.clone(),
            scoped_entity,
            timeline_filter: self.connections_within_timeline_range,
            timeline_range: self.timeline_range,
            pair_filter: self.connections_pair_filter,
            sort: self.link_sort,
        }
    }

    fn prepare_connection_table_rows(
        &mut self,
        scoped_entity: Option<Uuid>,
    ) -> (
        std::sync::Arc<Vec<usize>>,
        Option<std::sync::Arc<Vec<ConnectionGroup>>>,
    ) {
        let key = self.connection_table_cache_key(scoped_entity);
        let cache_matches = self
            .connections_table_cache
            .as_ref()
            .is_some_and(|cache| cache.key == key);
        if cache_matches
            && (self.link_table_view == LinkTableView::LinkRecords
                || self
                    .connections_table_cache
                    .as_ref()
                    .is_some_and(|cache| cache.groups.is_some()))
        {
            let needs_groups = self.link_table_view == LinkTableView::Connections
                && self
                    .connections_table_cache
                    .as_ref()
                    .is_some_and(|cache| cache.groups.is_none());
            if needs_groups {
                let indices = self
                    .connections_table_cache
                    .as_ref()
                    .expect("matching connection table cache")
                    .indices
                    .clone();
                let mut groups =
                    grouped_connections(&self.case.entities, &self.case.links, &indices);
                sort_connection_groups(
                    &mut groups,
                    &self.case.links,
                    &self.case.entities,
                    self.link_sort,
                );
                let groups = std::sync::Arc::new(groups);
                if let Some(cache) = self.connections_table_cache.as_mut() {
                    cache.groups = Some(groups.clone());
                }
                return (indices, Some(groups));
            }
            let cache = self
                .connections_table_cache
                .as_ref()
                .expect("matching connection table cache");
            return (cache.indices.clone(), cache.groups.clone());
        }

        if self.link_table_view == LinkTableView::Connections {
            if self
                .connections_table_worker
                .as_ref()
                .is_some_and(|worker| worker.key != key)
                && let Some(worker) = self.connections_table_worker.take()
            {
                worker.cancel.store(true, Ordering::Release);
            }
            let completed = self
                .connections_table_worker
                .as_ref()
                .filter(|worker| worker.key == key)
                .map(|worker| worker.receiver.try_recv());
            match completed {
                Some(Ok(result)) if result.key == key => {
                    self.connections_table_worker = None;
                    let indices = Arc::new(result.indices);
                    let groups = Arc::new(result.groups);
                    self.connections_table_cache = Some(ConnectionTableCache {
                        key,
                        indices: indices.clone(),
                        groups: Some(groups.clone()),
                    });
                    self.status.clear();
                    return (indices, Some(groups));
                }
                Some(Ok(_)) | Some(Err(mpsc::TryRecvError::Disconnected)) => {
                    self.connections_table_worker = None;
                }
                Some(Err(mpsc::TryRecvError::Empty)) | None => {}
            }

            if self.connections_table_worker.is_none() {
                let terms = chart_search_terms(&self.data_query);
                let sort = self.link_sort;
                let source_filter = key.data_source_filter.clone();
                let needs_search = !terms.is_empty();
                if self
                    .connections_table_snapshot
                    .as_ref()
                    .is_none_or(|snapshot| snapshot.key != key)
                {
                    // Warm the entity-name index while the loading state is
                    // visible, so the first frame containing groups can stay
                    // focused on painting the visible rows.
                    let _ = self.cached_chart_entity_indices();
                    let entities = self
                        .case
                        .entities
                        .iter()
                        .map(|entity| {
                            (
                                entity.id,
                                entity.name.to_lowercase(),
                                entity.kind.to_lowercase(),
                                if needs_search {
                                    entity_search_text(entity).to_lowercase()
                                } else {
                                    String::new()
                                },
                            )
                        })
                        .collect::<Vec<_>>();
                    let entity_search_index = if needs_search {
                        entities
                            .iter()
                            .map(|(id, _, _, text)| (*id, text.clone()))
                            .collect()
                    } else {
                        HashMap::new()
                    };
                    self.connections_table_snapshot = Some(ConnectionTableSnapshot {
                        key: key.clone(),
                        entities,
                        entity_search_index,
                        links: Vec::with_capacity(self.case.links.len()),
                        next_link: 0,
                    });
                }
                let snapshot = self
                    .connections_table_snapshot
                    .as_mut()
                    .expect("connection snapshot initialized");
                let end = (snapshot.next_link + CONNECTION_TABLE_SNAPSHOT_BATCH)
                    .min(self.case.links.len());
                for (index, link) in self.case.links[snapshot.next_link..end].iter().enumerate() {
                    let sort_text = match sort {
                        LinkSort::RecordId => link.connection_id.to_lowercase(),
                        LinkSort::Relationship => link.label.to_lowercase(),
                        LinkSort::Date => link.date.clone(),
                        LinkSort::SourceReference => link.source_reference.to_lowercase(),
                        LinkSort::Source | LinkSort::Target | LinkSort::Confidence => String::new(),
                    };
                    let search_text = needs_search
                        .then(|| link_search_text_indexed(link, &snapshot.entity_search_index));
                    snapshot.links.push(ConnectionTableWorkerLink {
                        index: snapshot.next_link + index,
                        from: link.from,
                        to: link.to,
                        source_matches: source_filter
                            .as_deref()
                            .is_none_or(|source| link.ingest_source.as_deref() == Some(source)),
                        date: (key.timeline_filter || sort == LinkSort::Date)
                            .then(|| link.date.clone()),
                        search_text,
                        sort_text,
                        confidence: link.confidence,
                    });
                }
                snapshot.next_link = end;
                if end < self.case.links.len() {
                    self.connections_table_cache = Some(ConnectionTableCache {
                        key: key.clone(),
                        indices: Arc::new(Vec::new()),
                        groups: None,
                    });
                    self.status = format!(
                        "PREPARING CONNECTIONS OVERVIEW Â· {end}/{} link records",
                        self.case.links.len()
                    );
                    return (Arc::new(Vec::new()), None);
                }
                let snapshot = self
                    .connections_table_snapshot
                    .take()
                    .expect("connection snapshot complete");
                let entities = snapshot.entities;
                let links = snapshot.links;
                let _entity_search_index = snapshot.entity_search_index;
                let worker_key = key.clone();
                let cancel = Arc::new(AtomicBool::new(false));
                let worker_cancel = cancel.clone();
                let progress = Arc::new(AtomicUsize::new(0));
                let worker_progress = progress.clone();
                let (sender, receiver) = mpsc::channel();
                let spawned = std::thread::Builder::new()
                    .name("connections-overview".into())
                    .spawn(move || {
                        let entity_order = entities
                            .iter()
                            .map(|(id, name, kind, _)| (*id, (name.as_str(), kind.as_str())))
                            .collect::<HashMap<_, _>>();
                        let entity_search = entities
                            .iter()
                            .filter(|(_, _, _, text)| !text.is_empty())
                            .map(|(id, _, _, text)| (*id, text.clone()))
                            .collect::<HashMap<_, _>>();
                        let mut indices = Vec::new();
                        let mut grouped: HashMap<(Uuid, Uuid), Vec<usize>> = HashMap::new();
                        for (position, link) in links.iter().enumerate() {
                            if position % 1024 == 0 {
                                worker_progress.store(position, Ordering::Relaxed);
                                if worker_cancel.load(Ordering::Acquire) {
                                    return;
                                }
                            }
                            if worker_key
                                .scoped_entity
                                .is_some_and(|id| link.from != id && link.to != id)
                            {
                                continue;
                            }
                            if !link.source_matches {
                                continue;
                            }
                            if worker_key.timeline_filter {
                                let Some((start, end)) = worker_key.timeline_range else {
                                    continue;
                                };
                                if !link
                                    .date
                                    .as_deref()
                                    .and_then(parse_iso_date_ordinal)
                                    .is_some_and(|day| (start..=end).contains(&day))
                                {
                                    continue;
                                }
                            }
                            if let Some((first, second)) = worker_key.pair_filter
                                && !((link.from == first && link.to == second)
                                    || (link.from == second && link.to == first))
                            {
                                continue;
                            }
                            let matches = terms.iter().all(|term| {
                                link.search_text
                                    .as_deref()
                                    .is_some_and(|text| text.contains(term))
                                    || entity_search
                                        .get(&link.from)
                                        .is_some_and(|text| text.contains(term))
                                    || entity_search
                                        .get(&link.to)
                        ã¾øïoÊ×¬¢h­µçH››Ù\Âˆš]\Š
Bˆ›X\
›Ù_›ÙKœ›ÞWØÛÝ[
BˆœÝ[NŽ\Ú^™OŠ
Kˆ[˜[\Ú\Ëœ›ÞY\Ë›[Š
Bˆ
NÂˆ\ÜÙ\Ù\HJˆÝ™\šY]Âˆ››Ù\Âˆš]\Š
Bˆ›X\
›Ù_›ÙK˜\XÝ[][Û—ØÛÝ[
BˆœÝ[NŽ\Ú^™OŠ
Kˆˆ
NÂˆB‚ˆÖÝ\ÝBˆ›ˆ]XÝYØÛÛ[][š]WÜÛ˜\ÚÝØØXÚ\×Ù[œÙWÜÚ[×ØœšYÙWÙYÙ\Ê
HÂˆ][]Y\Îˆ™XÏÏˆH
‹Ž
Bˆ›X\
[™^
]ZYŽ™œ›ÛWÝLLŽ
[™^
ÈJK›Ü›X]J”Ú[ÈÚ[™^HŠJJBˆ˜ÛÛXÝ

NÂˆ]]][šÜÈH™XÎŽ›™]Ê
NÂˆ›ÜˆÝ\[ˆÌHÂˆ›ÜˆY[ˆÝ\‹œÝ\
ÈÂˆ›ÜˆšYÚ[ˆY
ÈK‹œÝ\
ÈÂˆ[šÜËœ\Ú

[]Y\ÖÛYKŒ[]Y\ÖÜšYÚKŒ˜[ÙJJNÂˆBˆBˆBˆ[šÜËœ\Ú

[]Y\ÖÌ×KŒ[]Y\ÖÍKŒ˜[ÙJJNÂ‚ˆ][˜[\Ú\ÈHÝ\\ŽŽ™]XÝYØÛÛ[][š]WØ[˜[\Ú\×ÜÛ˜\ÚÝ
	™[]Y\Ë	›[šÜÊNÂ‚ˆ\ÜÙ\Ù\HJ[˜[\Ú\Ë™Ü›Ý\Ë›[Š
KŠNÂˆ\ÜÙ\Ù\HJ[˜[\Ú\ËšY\˜\˜ÚWÛ]™[Ë›[Š
KJNÂˆ\ÜÙ\Ù\HJ[˜[\Ú\ËšY\˜\˜ÚWÛ™ZYÚ›ÜœÖÌK›[Š
KŠNÂˆ\ÜÙ\Ù\HJ[˜[\Ú\ËšY\˜\˜ÚWØœšYÙ\ÖÌK\ÚÙ]Ž™œ›ÛJÊJWJJNÂˆB‚ˆÖÝ\ÝBˆ›ˆ]XÝYØÛÛ[][š]WÚ[\˜XÝ[Ûœ×ÜÙ\\˜]WÜ™XÛÜ™ÜZ\—Ø[™Ù\™XÝ[Û—ØÛÝ[Ê
HÂˆ]]]Ø\ÙHHÝ\\ŽŽ™[[×ØØ\ÙJ
NÂˆØ\ÙK™[]Y\ÈH
‹Ž
Bˆ›X\
[™^Âˆ]˜[YHHYˆ[™^Âˆ›Ü›X]J^Ú[™^HŠBˆH[ÙHÂˆ›Ü›X]JžÚ[™^HŠBˆNÂˆ^[Ý]Ù[]J	›˜[YK”T”ÓÓˆ‹˜[ÙJBˆJBˆ˜ÛÛXÝ

NÂˆ]YÎˆ™XÏ]ZYˆHØ\ÙK™[]Y\Ëš]\Š
K›X\
[]_[]KšY
K˜ÛÛXÝ

NÂˆØ\ÙK›[šÜË˜ÛX\Š
NÂˆ]XZÙWÛ[šÈHœ›ÛKË\™XÝYÝ\\ŽŽ“[šÈÂˆœ›ÛKˆËˆÛÛ›™XÝ[Û—ÚYˆ]ZYŽ›™]×Ý

K×ÜÝš[™Ê
KˆX™[ˆÓÓ•PÕÈ‹š[Ê
Kˆ]NˆÝš[™ÎŽ›™]Ê
KˆÛÛ™šY[˜ÙNˆ‹ˆ\™XÝYˆ›Ý\ÎˆÝš[™ÎŽ›™]Ê
KˆÛÝ\˜ÙWÛ›Ý\ÎˆÝš[™ÎŽ›™]Ê
KˆÛÝ\˜ÙWÜ™Y™\™[˜ÙNˆÝš[™ÎŽ›™]Ê
Kˆ[™Ù\ÝÜÛÝ\˜ÙNˆ›Û™Kˆ]šX]\Îˆ™XÎŽ›™]Ê
KˆNÂˆ›Üˆ
Ý\[™
H[ˆÊ
K

WHÂˆ›ÜˆY[ˆÝ\‹™[™Âˆ›ÜˆšYÚ[ˆY
ÈK‹™[™ÂˆØ\ÙK›[šÜËœ\Ú
XZÙWÛ[šÊYÖÛYKYÖÜšYÚK˜[ÙJJNÂˆBˆBˆBˆØ\ÙK›[šÜË™^[™
ÂˆXZÙWÛ[šÊYÖÌ×KYÖÍKYJKˆXZÙWÛ[šÊYÖÍKYÖÌ×KYJKˆXZÙWÛ[šÊYÖÌ×KYÖÍKYJKˆXZÙWÛ[šÊYÖÌ—KYÖÍWK˜[ÙJKˆXZÙWÛ[šÊYÖÌWKYÖÍ—KYJKˆXZÙWÛ[šÊYÖÌ—K]ZYŽ›™]×Ý

KYJKˆXZÙWÛ[šÊYÖÌWKYÖÌWKYJKˆJNÂ‚ˆ][˜[\Ú\ÈHÝ\\ŽŽ™]XÝYØÛÛ[][š]WØ[˜[\Ú\Ê	˜Ø\ÙJNÂˆ\ÜÙ\Ù\HJˆ[˜[\Ú\Ë™Ü›Ý\Ëš]\Š
K›X\
™XÎŽ›[ŠK˜ÛÛXÝŽ™XÏÏŠ
KˆÍBˆ
NÂˆ\ÜÙ\Ù\HJ[˜[\Ú\Ëš[\˜XÝ[ÛœË›[Š
KJNÂˆ][\˜XÝ[ÛˆH	˜[˜[\Ú\Ëš[\˜XÝ[ÛœÖÌNÂˆ\ÜÙ\Ù\HJ[\˜XÝ[Û‹œ™[][ÛœÚ\Ü™XÛÜ™ØÛÝ[JNÂˆ\ÜÙ\Ù\HJ[\˜XÝ[Û‹™\Ý[˜ÝÙ[™Ú[ÜZ\—ØÛÝ[ÊNÂˆYˆ[˜[\Ú\Ë™Ü›Ý\ÖÚ[\˜XÝ[Û‹™š\œÝØÛÛ[][š]WK˜ÛÛZ[œÊ	šYÖÌJHÂˆ\ÜÙ\Ù\HJ[\˜XÝ[Û‹™š\œÝÝ×ÜÙXÛÛ™Ü™XÛÜ™ØÛÝ[ÊNÂˆ\ÜÙ\Ù\HJ[\˜XÝ[Û‹œÙXÛÛ™Ý×Ùš\œÝÜ™XÛÜ™ØÛÝ[JNÂˆH[ÙHÂˆ\ÜÙ\Ù\HJ[\˜XÝ[Û‹™š\œÝÝ×ÜÙXÛÛ™Ü™XÛÜ™ØÛÝ[JNÂˆ\ÜÙ\Ù\HJ[\˜XÝ[Û‹œÙXÛÛ™Ý×Ùš\œÝÜ™XÛÜ™ØÛÝ[ÊNÂˆBˆ\ÜÙ\Ù\HJ[\˜XÝ[Û‹[™\™XÝYÜ™XÛÜ™ØÛÝ[JNÂˆ\ÜÙ\Ù\HJ[\˜XÝ[Û‹›[š×Ú[™XÙ\ËÌL‹LËMMKM—JNÂˆ\ÜÙ\Ù\HJ[˜[\Ú\Ë™Ü›Ý\ÖÚ[\˜XÝ[Û‹™š\œÝØÛÛ[][š]WK›[Š
K
NÂˆ\ÜÙ\Ù\HJ[˜[\Ú\Ë™Ü›Ý\ÖÚ[\˜XÝ[Û‹œÙXÛÛ™ØÛÛ[][š]WK›[Š
K
NÂˆ\ÜÙ\Û™HJ[\˜XÝ[Û‹™š\œÝØÛÛ[][š]K[\˜XÝ[Û‹œÙXÛÛ™ØÛÛ[][š]JNÂˆ\ÜÙ\Jˆ[˜[\Ú\Ëœ›ÞY\Ëš\×Ù[\J
Kˆš[\›˜[Y\È\ÈÛÛXÝÚ]Û™H^\›˜[ÛÛ[][š]HÈ›ÝXZÙH[ˆ[\‹XÛÛ[][š]H›ÞH‚ˆ
NÂˆB‚ˆÖÝ\ÝBˆ›ˆÛÛ[][š]WÜ][ÝY[Û^[Ý]Ú\×Ù]\›Z[š\ÝX×Ø[™Ý\Ù\×ÙÜ˜\ØÛÛÜ™[˜]\Ê
HÂˆ]]]Ø\ÙHHÝ\\ŽŽ™[[×ØØ\ÙJ
NÂˆØ\ÙK™[]Y\ÈH
‹Ž
Bˆ›X\
[™^^[Ý]Ù[]J	™›Ü›X]J‘Ü›Ý\Y[X™\ˆÚ[™^HŠK”T”ÓÓˆ‹˜[ÙJJBˆ˜ÛÛXÝ

NÂˆ]YÎˆ™XÏÏˆHØ\ÙK™[]Y\Ëš]\Š
K›X\
[]_[]KšY
K˜ÛÛXÝ

NÂˆØ\ÙK›[šÜË˜ÛX\Š
NÂˆ›ÜˆÝ\[ˆÌHÂˆ›ÜˆY[ˆÝ\‹œÝ\
ÈÂˆ›ÜˆšYÚ[ˆY
ÈK‹œÝ\
ÈÂˆØ\ÙK›[šÜËœ\Ú
Ý\\ŽŽ“[šÈÂˆœ›ÛNˆYÖÛYKˆÎˆYÖÜšYÚKˆÛÛ›™XÝ[Û—ÚYˆ]ZYŽ›™]×Ý

K×ÜÝš[™Ê
KˆX™[ˆ’S•T“S‹š[Ê
Kˆ]NˆÝš[™ÎŽ›™]Ê
KˆÛÛ™šY[˜ÙNˆ‹ˆ\™XÝYˆ˜[ÙKˆ›Ý\ÎˆÝš[™ÎŽ›™]Ê
KˆÛÝ\˜ÙWÛ›Ý\ÎˆÝš[™ÎŽ›™]Ê
KˆÛÝ\˜ÙWÜ™Y™\™[˜ÙNˆÝš[™ÎŽ›™]Ê
Kˆ[™Ù\ÝÜÛÝ\˜ÙNˆ›Û™Kˆ]šX]\Îˆ™XÎŽ›™]Ê
KˆJNÂˆBˆBˆBˆØ\ÙK›[šÜËœ\Ú
Ý\\ŽŽ“[šÈÂˆœ›ÛNˆYÖÌ×KˆÎˆYÖÍKˆÛÛ›™XÝ[Û—ÚYˆ]ZYŽ›™]×Ý

K×ÜÝš[™Ê
KˆX™[ˆ”’QÑH‹š[Ê
Kˆ]NˆÝš[™ÎŽ›™]Ê
KˆÛÛ™šY[˜ÙNˆ‹ˆ\™XÝYˆYKˆ›Ý\ÎˆÝš[™ÎŽ›™]Ê
KˆÛÝ\˜ÙWÛ›Ý\ÎˆÝš[™ÎŽ›™]Ê
KˆÛÝ\˜ÙWÜ™Y™\™[˜ÙNˆÝš[™ÎŽ›™]Ê
Kˆ[™Ù\ÝÜÛÝ\˜ÙNˆ›Û™Kˆ]šX]\Îˆ™XÎŽ›™]Ê
KˆJNÂ‚ˆ][˜[\Ú\ÈHÝ\\ŽŽ™]XÝYØÛÛ[][š]WØ[˜[\Ú\Ê	˜Ø\ÙJNÂˆ\ÜÙ\Ù\HJ[˜[\Ú\Ë™Ü›Ý\Ë›[Š
KŠNÂˆ\ÜÙ\J[˜[\Ú\Ëœ][ÝY[ÜÜÚ][ÛœËš\×Ù[\J
JNÂˆ]š\œÝHÝ\\ŽŽ˜ÛÛ[][š]WÜ][ÝY[Û^[Ý]
	˜[˜[\Ú\ÊNÂˆ]ÙXÛÛ™HÝ\\ŽŽ˜ÛÛ[][š]WÜ][ÝY[Û^[Ý]
	˜[˜[\Ú\ÊNÂˆ\ÜÙ\Ù\HJš\œÝ›[Š
K[˜[\Ú\Ë™Ü›Ý\Ë›[Š
JNÂˆ\ÜÙ\Ù\HJš\œÝÙXÛÛ™
NÂˆ\ÜÙ\Û™HJš\œÝÌKš\œÝÌWJNÂˆ]™XÝHYÝZNŽ”™XÝŽ™œ›ÛWÛZ[—ÜÚ^™JYÝZNŽœÜÌŠŒŒ
KYÝZNŽ™XÌŠLŒŒ
JNÂˆ]]]ÜÚ][Û™YH[˜[\Ú\ÎÂˆÜÚ][Û™Yœ][ÝY[ÜÜÚ][ÛœÈHš\œÝÂˆ]YBˆÝ\\ŽŽšY\˜\˜ÚWÙÜ˜\ÜØÜ™Y[—ÜÜÚ][ÛŠ	œÜÚ][Û™Y™XÝKŒYÝZNŽ•™XÌŽŽ–‘T“ÊBˆ[Ü˜\

NÂˆ]šYÚBˆÝ\\ŽŽšY\˜\˜ÚWÙÜ˜\ÜØÜ™Y[—ÜÜÚ][ÛŠ	œÜÚ][Û™YK™XÝKŒYÝZNŽ•™XÌŽŽ–‘T“ÊBˆ[Ü˜\

NÂˆ\ÜÙ\JY™\Ý[˜ÙWÜÜJšYÚ
HˆKŒ
NÂˆB‚ˆÖÝ\ÝBˆ›ˆ\™[Ü][ÝY[Û^[Ý]Ý\Ù\×Ü\™[ÙYÙ\×Ú[œÝXYÛÙ—ØÚ[ØÙ[›ÚYÊ
HÂˆ]˜\ÙWÜÜÚ][ÛœÈH™XÈVÂˆ
—ÍMML×ÌLÊKˆ
×ÎL—ÍŽ
Kˆ
M×ÌÌËL×ÌLÊKˆ
NÍŒÎL—ÍŽ
Kˆ
Ì—ÍÍŽ—ÍMM
Kˆ
Ì—ÍÍŽNÎNŠKˆNÂˆ][˜[\Ú\ÈHÝ\\ŽŽÛÛ[][š]P[˜[\Ú\ÈÂˆÜ›Ý\Îˆ
K‹MŠBˆ›X\
[]_™XÈVÕ]ZYŽ™œ›ÛWÝLLŽ
[]JWJBˆ˜ÛÛXÝ

KˆY\˜\˜ÚWÛ]™[Îˆ™XÈVÂˆ™XÈVÝ™XÈVÌK™XÈVÌWK™XÈVÌ—K™XÈVÌ×K™XÈVÍK™XÈVÍWWKˆ™XÈVÝ™XÈVÌWK™XÈVÌ‹×K™XÈVÍWWKˆKˆ[\˜XÝ[ÛœÎˆ™XÈVÂˆÝ\\ŽŽÛÛ[][š]R[\˜XÝ[ÛˆÂˆš\œÝØÛÛ[][š]NˆˆÙXÛÛ™ØÛÛ[][š]Nˆ‹ˆ\Ý[˜ÝÙ[™Ú[ÜZ\—ØÛÝ[ˆˆ‹‘Y˜][Ž™Y˜][

BˆKˆÝ\\ŽŽÛÛ[][š]R[\˜XÝ[ÛˆÂˆš\œÝØÛÛ[][š]Nˆ‹ˆÙXÛÛ™ØÛÛ[][š]Nˆˆ\Ý[˜ÝÙ[™Ú[ÜZ\—ØÛÝ[ˆKˆ‹‘Y˜][Ž™Y˜][

BˆKˆKˆ][ÝY[ÜÜÚ][ÛœÎˆ˜\ÙWÜÜÚ][ÛœË˜ÛÛ™J
Kˆ‹‘Y˜][Ž™Y˜][

BˆNÂ‚ˆ]š\œÝHÝ\\ŽŽ˜ÛÛ[][š]WÚY\˜\˜ÚWÜ][ÝY[Û^[Ý]
	˜[˜[\Ú\ÊNÂˆ]ÙXÛÛ™HÝ\\ŽŽ˜ÛÛ[][š]WÚY\˜\˜ÚWÜ][ÝY[Û^[Ý]
	˜[˜[\Ú\ÊNÂ‚ˆ\ÜÙ\Ù\HJš\œÝÙXÛÛ™˜[Y\˜\˜ÚH^[Ý]È\™H]\›Z[š\ÝXÈŠNÂˆ\ÜÙ\Û™HJˆš\œÝÌK˜\ÙWÜÜÚ][ÛœËˆ˜˜\ÙH^[Ý]Ù™œÙ]È\™H™\ÝY™[™X]Z\ˆÜ˜\[]™[\™[È‚ˆ
NÂˆ\ÜÙ\Ù\HJš\œÝÌWK›[Š
KÊNÂˆ]ÜšYÚ[˜[ØÚ[ØÙ[›ÚYH
ˆ

˜\ÙWÜÜÚ][ÛœÖÌKŒ\È\Ú^™H
È˜\ÙWÜÜÚ][ÛœÖÌWKŒ\È\Ú^™JHÈŠH\ÈLM‹ˆ

˜\ÙWÜÜÚ][ÛœÖÌKŒH\È\Ú^™H
È˜\ÙWÜÜÚ][ÛœÖÌWKŒH\È\Ú^™JHÈŠH\ÈLM‹ˆ
NÂˆ\ÜÙ\Û™HJˆš\œÝÌWVÌKÜšYÚ[˜[ØÚ[ØÙ[›ÚYˆœ\™[ÜÚ][ÛœÈ›ÛÝÈHÙZYÚY\™[Ü˜\˜]\ˆ[ˆ˜]ÈÚ[Ù[›ÚYÈ‚ˆ
NÂˆ\ÜÙ\Û™HJš\œÝÌWVÌKš\œÝÌWVÌWJNÂˆ\ÜÙ\Û™HJš\œÝÌWVÌWKš\œÝÌWVÌ—JNÂˆ›Üˆ
\™[ÚYÚ[ÚYÊH[ˆÖÌWKÌ‹×KÍWWKš]\Š
K™[[Y\˜]J
HÂˆ]Ú[ØÙ[\ˆH
ˆ

š\œÝÌVØÚ[ÚYÖÌWKŒ\È\Ú^™H
Èš\œÝÌVØÚ[ÚYÖÌWWKŒ\È\Ú^™JHÈŠBˆ\ÈLM‹ˆ

š\œÝÌVØÚ[ÚYÖÌWKŒH\È\Ú^™H
Èš\œÝÌVØÚ[ÚYÖÌWWKŒH\È\Ú^™JHÈŠBˆ\ÈLM‹ˆ
NÂˆ\ÜÙ\Jˆš\œÝÌWVÜ\™[ÚYKŒ˜Xœ×ÙY™ŠÚ[ØÙ[\‹Œ
HHBˆ	‰ˆš\œÝÌWVÜ\™[ÚYKŒK˜Xœ×ÙY™ŠÚ[ØÙ[\‹ŒJHHKˆœ\™[[˜ÚÜˆ™[XZ[œÈ]HÙ[\ˆÙˆ]ÈÚ[™[ˆ›ÜˆÛXÚË]Ë^›ÛÛH‚ˆ
NÂˆBˆ]]]Ú]Ý]ÙYÙ\ÈH[˜[\Ú\Ë˜ÛÛ™J
NÂˆÚ]Ý]ÙYÙ\Ëš[\˜XÝ[ÛœË˜ÛX\Š
NÂˆ\ÜÙ\Û™HJˆš\œÝÌWKˆÝ\\ŽŽ˜ÛÛ[][š]WÚY\˜\˜ÚWÜ][ÝY[Û^[Ý]
	Ú]Ý]ÙYÙ\ÊVÌWKˆ™\Ý[˜Ý\Z\ˆ\™[Y\ÈY™™XÝHÛØ\œÙH^[Ý]‚ˆ
NÂˆB‚ˆÖÝ\ÝBˆ›ˆ[œÙWÜ\™[Ü][ÝY[Û^[Ý]Ý\Ù\×ÝWØ]˜Z[X›WÙÜ˜\ØØ[˜\Ê
HÂˆ]Ü›Ý\ØÛÝ[HÂˆ]˜\ÙWØÛÝ[HÜ›Ý\ØÛÝ[
ˆŽÂˆ]]][˜[\Ú\ÈHÝ\\ŽŽÛÛ[][š]P[˜[\Ú\ÈÂˆÜ›Ý\Îˆ
‹˜˜\ÙWØÛÝ[
Bˆ›X\
[™^™XÈVÕ]ZYŽ™œ›ÛWÝLLŽ
[™^\ÈLLŽ
ÈJWJBˆ˜ÛÛXÝ

KˆY\˜\˜ÚWÛ]™[Îˆ™XÈVÂˆ
‹˜˜\ÙWØÛÝ[
K›X\
[™^™XÈVÚ[™^JK˜ÛÛXÝ

Kˆ
‹™Ü›Ý\ØÛÝ[
Bˆ›X\
\™[™XÈVÜ\™[
ˆ‹\™[
ˆˆ
ÈWJBˆ˜ÛÛXÝ

KˆKˆ[\˜XÝ[ÛœÎˆ
‹™Ü›Ý\ØÛÝ[
Bˆ™›]ÛX\
š\œÝÜ\™[Âˆ
š\œÝÜ\™[
ÈK‹™Ü›Ý\ØÛÝ[
K›X\
[Ý™HÙXÛÛ™Ü\™[ÂˆÝ\\ŽŽÛÛ[][š]R[\˜XÝ[ÛˆÂˆš\œÝØÛÛ[][š]Nˆš\œÝÜ\™[
ˆ‹ˆÙXÛÛ™ØÛÛ[][š]NˆÙXÛÛ™Ü\™[
ˆ‹ˆ\Ý[˜ÝÙ[™Ú[ÜZ\—ØÛÝ[ˆLˆ‹‘Y˜][Ž™Y˜][

BˆBˆJBˆJBˆ˜ÛÛXÝ

Kˆ‹‘Y˜][Ž™Y˜][

BˆNÂˆ[˜[\Ú\Ëœ][ÝY[ÜÜÚ][ÛœÈHÝ\\ŽŽ˜ÛÛ[][š]WÜ][ÝY[Û^[Ý]
	˜[˜[\Ú\ÊNÂ‚ˆ]^[Ý]ÈHÝ\\ŽŽ˜ÛÛ[][š]WÚY\˜\˜ÚWÜ][ÝY[Û^[Ý]
	˜[˜[\Ú\ÊNÂˆ]\™[ÈH	›^[Ý]ÖÌWNÂˆ]Ü[—ÞH\™[Ëš]\Š
K›X\
ÜÚ][ÛŸÜÚ][Û‹Œ
K›X^

K[Ü˜\

BˆH\™[Ëš]\Š
K›X\
ÜÚ][ÛŸÜÚ][Û‹Œ
K›Z[Š
K[Ü˜\

NÂˆ]Ü[—ÞHH\™[Ëš]\Š
K›X\
ÜÚ][ÛŸÜÚ][Û‹ŒJK›X^

K[Ü˜\

BˆH\™[Ëš]\Š
K›X\
ÜÚ][ÛŸÜÚ][Û‹ŒJK›Z[Š
K[Ü˜\

NÂ‚ˆ\ÜÙ\Ù\HJ\™[Ë›[Š
KÜ›Ý\ØÛÝ[
NÂˆš[ˆJˆ”USÕQS•ÓVSÕUÑ’U\™[Ï^ÙÜ›Ý\ØÛÝ[HÜ[—Þ^ßHÜ[—ÞO^ßH›Ü›X[^™YÜÜ[^Î‹ŒßH‹ˆÜ[—ÞˆÜ[—ÞKˆÜ[—Þ›X^
Ü[—ÞJH\ÈÈLMŽŽ“PV\Èˆ
NÂˆ\ÜÙ\JˆÜ[—Þ›X^
Ü[—ÞJHH
LMŽŽ“PV\ÈŒÌˆ
ˆÌJH\ÈLM‹ˆ™[œÙHÛØ\œÙHÜÛÙÞHÚÝ[ØØÝ\H[ÜÝÙˆH]˜Z[X›HÜ˜\Ø[˜\ÈÚ[HX]š[™È›ÛÛH›Üˆ]È™\ÝYÚ[^[Ý]ØœÙ\™YÜ[œÈÜÜ[—ÞpåÞÜÜ[—Þ_H‚ˆ
NÂˆ\ÜÙ\J\™[Ëš]\Š
K˜[

J_Âˆ
LMŽŽ“PV\ÈŒÌˆ
ˆŒÊH\ÈLMˆH
žˆ	‰ˆ
žH
LMŽŽ“PV\ÈŒÌˆ
ˆŽLÊH\ÈLM‚ˆ	‰ˆ
LMŽŽ“PV\ÈŒÌˆ
ˆŒÊH\ÈLMˆH
žBˆ	‰ˆ
žHH
LMŽŽ“PV\ÈŒÌˆ
ˆŽLÊH\ÈLM‚ˆJJNÂˆB‚ˆÖÝ\ÝBˆ›ˆÛÛ[][š]WÜ\][Û—Ø[™Ü][ÝY[Û^[Ý]ÚYÛ›Ü™WÙ\XØ]WÜ™XÛÜ™Ý›Û[YJ
HÂˆ]]]Ø\ÙHHÝ\\ŽŽ™[[×ØØ\ÙJ
NÂˆØ\ÙK™[]Y\ÈH
‹ŒLŠBˆ›X\
[™^^[Ý]Ù[]J	™›Ü›X]J”][ÝY[Y[X™\ˆÚ[™^HŠK”T”ÓÓˆ‹˜[ÙJJBˆ˜ÛÛXÝ

NÂˆ]YÎˆ™XÏÏˆHØ\ÙK™[]Y\Ëš]\Š
K›X\
[]_[]KšY
K˜ÛÛXÝ

NÂˆ]XZÙWÛ[šÈHœ›ÛKË\™XÝYÝ\\ŽŽ“[šÈÂˆœ›ÛKˆËˆÛÛ›™XÝ[Û—ÚYˆ]ZYŽ›™]×Ý

K×ÜÝš[™Ê
KˆX™[ˆÓÓ•PÕÈ‹š[Ê
Kˆ]NˆÝš[™ÎŽ›™]Ê
KˆÛÛ™šY[˜ÙNˆ‹ˆ\™XÝYˆ›Ý\ÎˆÝš[™ÎŽ›™]Ê
KˆÛÝ\˜ÙWÛ›Ý\ÎˆÝš[™ÎŽ›™]Ê
KˆÛÝ\˜ÙWÜ™Y™\™[˜ÙNˆÝš[™ÎŽ›™]Ê
Kˆ[™Ù\ÝÜÛÝ\˜ÙNˆ›Û™Kˆ]šX]\Îˆ™XÎŽ›™]Ê
KˆNÂˆØ\ÙK›[šÜË˜ÛX\Š
NÂˆ›ÜˆÝ\[ˆÌHÂˆ›ÜˆY[ˆÝ\‹œÝ\
ÈÂˆ›ÜˆšYÚ[ˆY
ÈK‹œÝ\
ÈÂˆØ\ÙK›[šÜËœ\Ú
XZÙWÛ[šÊYÖÛYKYÖÜšYÚK˜[ÙJJNÂˆBˆBˆBˆØ\ÙK›[šÜËœ\Ú
XZÙWÛ[šÊYÖÌ×KYÖÍKYJJNÂˆØ\ÙK›[šÜËœ\Ú
XZÙWÛ[šÊYÖÍ×KYÖÎKYJJNÂˆ]˜\Ù[[™HHÝ\\ŽŽ™]XÝYØÛÛ[][š]WØ[˜[\Ú\Ê	˜Ø\ÙJNÂˆ\ÜÙ\Ù\HJ˜\Ù[[™K™Ü›Ý\Ë›[Š
KÊNÂˆ\ÜÙ\Ù\HJ˜\Ù[[™Kš[\˜XÝ[ÛœË›[Š
KŠNÂˆ]˜\Ù[[™WÜÜÚ][ÛœÈHÝ\\ŽŽ˜ÛÛ[][š]WÜ][ÝY[Û^[Ý]
	˜˜\Ù[[™JNÂ‚ˆËÈ™\X][™ÈHœšYÙHYÈXÝ]š]H›Û[YHÚ]Ý]Y[™ÈÝXÝ\˜[ˆËÈ\™XÝY\˜ÜËˆ]]\Ý›ÝÚ[™ÙHÛÛ[][š]HY[X™\œÚ\Üˆ^[Ý]‚ˆ]™\X]YÜZ\ˆHØ\ÙBˆ›[šÜÂˆš]\Š
Bˆ™š[™
[šß[šË™œ›ÛHOHYÖÌ×JBˆ[Ü˜\

Bˆ˜ÛÛ™J
NÂˆ›ÜˆÈ[ˆ‹ŒLÂˆ]]]\XØ]HH™\X]YÜZ\‹˜ÛÛ™J
NÂˆ\XØ]K˜ÛÛ›™XÝ[Û—ÚYH]ZYŽ›™]×Ý

K×ÜÝš[™Ê
NÂˆØ\ÙK›[šÜËœ\Ú
\XØ]JNÂˆBˆ]™\X]YHÝ\\ŽŽ™]XÝYØÛÛ[][š]WØ[˜[\Ú\Ê	˜Ø\ÙJNÂˆ\ÜÙ\Ù\HJ™\X]Y™Ü›Ý\Ë˜\Ù[[™K™Ü›Ý\ÊNÂˆ\ÜÙ\Jˆ™\X]Y˜Ü›ÜÜ×ØÛÛ[][š]WÜ™XÛÜ™ØÛÝ[ˆ˜\Ù[[™K˜Ü›ÜÜ×ØÛÛ[][š]WÜ™XÛÜ™ØÛÝ[ˆHXÝ]š]H^Y\ˆÝ[ÛÝ[È™\X]Y™XÛÜ™È‚ˆ
NÂˆ\ÜÙ\Ù\HJˆ™\X]YÜÜÚ][Ûœ×Ù›Ü—ÜZ\œÊ	œ™\X]Y
K›[Š
Kˆ™\X]Y™Ü›Ý\Ë›[Š
Bˆ
NÂˆ\ÜÙ\Ù\HJ™\X]YÜÜÚ][Ûœ×Ù›Ü—ÜZ\œÊ	œ™\X]Y
K˜\Ù[[™WÜÜÚ][ÛœÊNÂˆB‚ˆ›ˆ™\X]YÜÜÚ][Ûœ×Ù›Ü—ÜZ\œÊ[˜[\Ú\Îˆ	œÝ\\ŽŽÛÛ[][š]P[˜[\Ú\ÊHOˆ™XÏ
LM‹LMŠOˆÂˆÝ\\ŽŽ˜ÛÛ[][š]WÜ][ÝY[Û^[Ý]
[˜[\Ú\ÊBˆB‚ˆÖÝ\ÝBˆ›ˆ\XÚ\][Û—ØÛÙY™šXÚY[ÛYX\Ý\™\×Ù\Ý[˜ÝÛ™ZYÚ›Ü—ÜÜ™XY

HÂˆ\ÜÙ\Ù\HJÝ\\ŽŽœ\XÚ\][Û—ØÛÙY™šXÚY[ÛZ[JÌKWJKL
NÂˆ\ÜÙ\Ù\HJÝ\\ŽŽœ\XÚ\][Û—ØÛÙY™šXÚY[ÛZ[JÌWJKÍÍJNÂˆ\ÜÙ\Ù\HJÝ\\ŽŽœ\XÚ\][Û—ØÛÙY™šXÚY[ÛZ[JÍËË×JK
NÂˆ\ÜÙ\Ù\HJÝ\\ŽŽœ\XÚ\][Û—ØÛÙY™šXÚY[ÛZ[J×JK
NÂˆB‚ˆÖÝ\ÝBˆ›ˆ›Ü›X[^™YØ™]ÙY[›™\Ü×Ú\×Ù^XÝÙ›Ü—ÜÛX[ÙÜ˜\×Ø[™Ü™\X]X›WÝÚ[—ÜØ[\Y

HÂˆ]]H™XÈVÝ™XÈVÌWK™XÈVÌ—K™XÈVÌK×K™XÈVÌ‹K™XÈVÌ×WNÂˆ]
]ÜØÛÜ™\Ë]ÜÛÝ\˜Ù\ÊHHÝ\\ŽŽ˜\›Þ[X]WÝ[™\™XÝYØ™]ÙY[›™\Ü×Û˜[›Ê	œ]
NÂˆ\ÜÙ\Ù\HJ]ÜÛÝ\˜Ù\ËJNÂˆ\ÜÙ\Ù\HJ]ÜØÛÜ™\ËÌLÌÌ—Í—ÍËLÌÌJNÂ‚ˆ]Ý\ˆH™XÈVÝ™XÈVÌK‹×K™XÈVÌK™XÈVÌK™XÈVÌWNÂˆ]
Ý\—ÜØÛÜ™\ËÝ\—ÜÛÝ\˜Ù\ÊHHÝ\\ŽŽ˜\›Þ[X]WÝ[™\™XÝYØ™]ÙY[›™\Ü×Û˜[›Ê	œÝ\ŠNÂˆ\ÜÙ\Ù\HJÝ\—ÜÛÝ\˜Ù\Ë
NÂˆ\ÜÙ\Ù\HJÝ\—ÜØÛÜ™\ËÌWÌÌÌJNÂ‚ˆ]]]\™ÙWÜ]H™XÈVÕ™XÎŽ›™]Ê
NÈLNÂˆ›Üˆ™\^[ˆ‹ŽNHÂˆ\™ÙWÜ]Ý™\^Kœ\Ú
™\^
ÈJNÂˆ\™ÙWÜ]Ý™\^
ÈWKœ\Ú
™\^
NÂˆBˆ]š\œÝHÝ\\ŽŽ˜\›Þ[X]WÝ[™\™XÝYØ™]ÙY[›™\Ü×Û˜[›Ê	›\™ÙWÜ]
NÂˆ]ÙXÛÛ™HÝ\\ŽŽ˜\›Þ[X]WÝ[™\™XÝYØ™]ÙY[›™\Ü×Û˜[›Ê	›\™ÙWÜ]
NÂˆ\ÜÙ\Ù\HJš\œÝŒK
NÂˆ\ÜÙ\Ù\HJˆš\œÝÙXÛÛ™ˆ™]\›Z[š\ÝXÈÛÝ\˜ÙHØ[\[™È]\Ý™H™\X]X›H‚ˆ
NÂˆ\ÜÙ\Jš\œÝŒÍLHˆš\œÝŒÌJNÂ‚ˆ]^Y\—ØÛÝ[HWÌLÂˆ]]]^Y\™YÙÜ˜\H™XÈVÕ™XÎŽ›™]Ê
NÈ^Y\—ØÛÝ[
ˆ—NÂˆ›Üˆ^Y\ˆ[ˆ‹›^Y\—ØÛÝ[HHÂˆ›ÜˆY[ˆ‹ŒˆÂˆ›ÜˆšYÚ[ˆ‹ŒˆÂˆ]š\œÝH^Y\ˆ
ˆˆ
ÈYÂˆ]ÙXÛÛ™H
^Y\ˆ
ÈJH
ˆˆ
ÈšYÚÂˆ^Y\™YÙÜ˜\Ùš\œÝKœ\Ú
ÙXÛÛ™
NÂˆ^Y\™YÙÜ˜\ÜÙXÛÛ™Kœ\Ú
š\œÝ
NÂˆBˆBˆBˆ]
^Y\™YÜØÛÜ™\Ë^Y\™YÜÛÝ\˜Ù\ÊHBˆÝ\\ŽŽ˜\›Þ[X]WÝ[™\™XÝYØ™]ÙY[›™\Ü×Û˜[›Ê	›^Y\™YÙÜ˜\
NÂˆ\ÜÙ\Ù\HJ^Y\™YÜÛÝ\˜Ù\Ë
NÂˆ\ÜÙ\J^Y\™YÜØÛÜ™\Ëš]\Š
K˜[žJØÛÜ™_
œØÛÜ™Hˆ
JNÂˆ\ÜÙ\J^Y\™YÜØÛÜ™\Ëš]\Š
K˜[
ØÛÜ™_
œØÛÜ™HHWÌÌÌ
JNÂˆB‚ˆÖÝ\ÝBˆ›ˆ\™XÝYØ™]ÙY[›™\Ü×Ù\Ý[™ÝZ\Ú\×ØÚZ[—Øœ›ÚÙ\—Ùœ›ÛWÛÝ]›Ý[™ÚXŠ
HÂˆ]\™XÝYØÚZ[ˆH™XÈVÝ™XÈVÌWK™XÈVÌ—K™XÈV×WNÂˆ]Ý]›Ý[™ÜÝ\ˆH™XÈVÝ™XÈVÌK—K™XÈV×K™XÈV×WNÂˆ]
ÚZ[—Ù\™XÝYÊHHÝ\\ŽŽ˜\›Þ[X]WØ™]ÙY[›™\Ü×Û˜[›Ê	™\™XÝYØÚZ[ŠNÂˆ]
Ý\—Ù\™XÝYÊHHÝ\\ŽŽ˜\›Þ[X]WØ™]ÙY[›™\Ü×Û˜[›Ê	›Ý]›Ý[™ÜÝ\ŠNÂˆ]
ÚZ[—Ý[™\™XÝYÊHBˆÝ\\ŽŽ˜\›Þ[X]WÝ[™\™XÝYØ™]ÙY[›™\Ü×Û˜[›Ê	–Ý™XÈVÌWK™XÈVÌ—K™XÈVÌWWJNÂˆ]
Ý\—Ý[™\™XÝYÊHBˆÝ\\ŽŽ˜\›Þ[X]WÝ[™\™XÝYØ™]ÙY[›™\Ü×Û˜[›Ê	–Ý™XÈVÌK—K™XÈVÌK™XÈVÌWJNÂˆ\ÜÙ\JÚZ[—Ù\™XÝYÌWHˆÝ\—Ù\™XÝYÌJNÂˆ\ÜÙ\Ù\HJÚZ[—Ý[™\™XÝYÌWKÝ\—Ý[™\™XÝYÌJNÂˆ\ÜÙ\Ù\HJÚZ[—Ù\™XÝYÌWKLÌÌ
NÂˆ\ÜÙ\Ù\HJÝ\—Ù\™XÝYÌK
NÂˆB‚ˆÖÝ\ÝBˆ›ˆÛÛ[][š]WÜ›ÞWÜ˜[šÚ[™×Ý\Ù\×Ø™]ÙY[›™\Ü×Ø™Y›Ü™WÛ™ZYÚ›Ü—ÜÜ™XY

HÂˆ]ÝXÝ\˜[Øœ›ÚÙ\ˆHÝ\\ŽŽÛÛ[][š]T›ÞHÂˆ[]WÚYˆ]ZYŽ™œ›ÛWÝLLŽ
JKˆ™]ÙY[›™\Ü×Û˜[›ÎˆŒÌÌˆ\XÚ\][Û—ØÛÙY™šXÚY[ÛZ[Nˆˆ‹‘Y˜][Ž™Y˜][

BˆNÂˆ]œ›ØYWÜÜ™XYØÛÛXÝHÝ\\ŽŽÛÛ[][š]T›ÞHÂˆ[]WÚYˆ]ZYŽ™œ›ÛWÝLLŽ
ŠKˆ™]ÙY[›™\Ü×Û˜[›ÎˆLÌÌˆ\XÚ\][Û—ØÛÙY™šXÚY[ÛZ[NˆLˆ‹‘Y˜][Ž™Y˜][

BˆNÂˆ\ÜÙ\Ù\HJˆÝ\\ŽŽ˜ÛÛ[][š]WÜ›ÞWÛÜ™\Š	œÝXÝ\˜[Øœ›ÚÙ\‹	˜œ›ØYWÜÜ™XYØÛÛXÝ
KˆÝŽ˜Û\Ž“Ü™\š[™ÎŽ“\ÜËˆšYÚ\ˆÚÜ\Ý\]œ›ÚÙ\˜YÙH˜[šÜÈ™Y›Ü™HÚY\ˆ™ZYÚ›ÜˆÜ™XY‚ˆ
NÂˆ]Ý]›Ý[™ÚXˆHÝ\\ŽŽÛÛ[][š]T›ÞHÂˆ[]WÚYˆ]ZYŽ™œ›ÛWÝLLŽ
ÊKˆ\™XÝYØ™]ÙY[›™\Ü×Û˜[›ÎˆÌÌÌˆ™]ÙY[›™\Ü×Û˜[›ÎˆMLÌÌˆ\Ý[˜ÝÛÝ]ØÛÛ[][š]WØÛÛXÝÎˆˆ‹‘Y˜][Ž™Y˜][

BˆNÂˆ]˜\œ›Ý×ØÛÛXÝHÝ\\ŽŽÛÛ[][š]T›ÞHÂˆ[]WÚYˆ]ZYŽ™œ›ÛWÝLLŽ

Kˆ\™XÝYØ™]ÙY[›™\Ü×Û˜[›ÎˆÌÌÌˆ™]ÙY[›™\Ü×Û˜[›ÎˆMLÌÌˆ\Ý[˜ÝÛÝ]ØÛÛ[][š]WØÛÛXÝÎˆKˆ\Ý[˜ÝÚ[—ØÛÛ[][š]WØÛÛXÝÎˆKˆ‹‘Y˜][Ž™Y˜][

BˆNÂˆ\ÜÙ\Ù\HJˆÝ\\ŽŽ˜ÛÛ[][š]WÜ›ÞWÛÜ™\Š	›Ý]›Ý[™ÚX‹	›˜\œ›Ý×ØÛÛXÝ
KˆÝŽ˜Û\Ž“Ü™\š[™ÎŽ“\ÜËˆ™\]X[X™]ÙY[›™\ÜÈ[]Y\È˜[šÈžHHœ›ØY\ˆ[˜ÛÛZ[™ËÛÝ]ÛÚ[™ÈÛÛ[][š]H™XXÚ‚ˆ
NÂ‚ˆ]\™XÝYØœ›ÚÙ\ˆHÝ\\ŽŽÛÛ[][š]T›ÞHÂˆ[]WÚYˆ]ZYŽ™œ›ÛWÝLLŽ
JKˆ\™XÝYØ™]ÙY[›™\Ü×Û˜[›ÎˆŒÌÌˆ™]ÙY[›™\Ü×Û˜[›ÎˆLÌÌˆ‹‘Y˜][Ž™Y˜][

BˆNÂˆ][™\™XÝYØœ›ÚÙ\ˆHÝ\\ŽŽÛÛ[][š]T›ÞHÂˆ[]WÚYˆ]ZYŽ™œ›ÛWÝLLŽ
ŠKˆ\™XÝYØ™]ÙY[›™\Ü×Û˜[›Îˆˆ™]ÙY[›™\Ü×Û˜[›ÎˆLÌÌˆ‹‘Y˜][Ž™Y˜][

BˆNÂˆ\ÜÙ\Ù\HJˆÝ\\ŽŽ˜ÛÛ[][š]WÜ›ÞWÛÜ™\Š	™\™XÝYØœ›ÚÙ\‹	[™\™XÝYØœ›ÚÙ\ŠKˆÝŽ˜Û\Ž“Ü™\š[™ÎŽ“\ÜËˆ™\™XÝYÚÜ\Ý\]œ›ÚÙ\˜YÙHXYÈ]™[ˆÚ[ˆH[™\™XÝYØÛÜ™H\ÈÝÙ\ˆ‚ˆ
NÂˆB‚ˆÖÝ\ÝBˆ›ˆ][ÝY[Ü›ÞWØ[˜ÚÜœ×Ø\™WÙ\Ý[˜ÝÙœ›ÛWØYÙÜ™YØ]YÜ›ÞWØÛÝ[Ê
HÂˆ]]]›ÙHHÝ\\ŽŽ‘[œÙPÛÛ[][š]QÜ˜\›ÙHÂˆ›ÞWØÛÝ[ˆËˆ›ÞWØ[˜ÚÜ—Ø™]ÙY[›™\Ü×Û˜[›ÎˆÛÛYJ
LÌÌÍLÌÌ
JKˆ›ÞWØ[˜ÚÜ—ØÛÛXÝÎˆÛÛYJÝ\\ŽŽ”›ÞP[˜ÚÜÛÛXÝÝ[[X\žHÂˆ\Ý[˜ÝÛ™ZYÚ›Ü—Ù[]Y\ÎˆËˆ\Ý[˜ÝÛÝ]Û™ZYÚ›Ü—Ù[]Y\ÎˆKˆ\Ý[˜ÝÚ[—Û™ZYÚ›Ü—Ù[]Y\Îˆˆ\Ý[˜ÝØÛÛ[][š]WØÛÛXÝÎˆ‹ˆ\Ý[˜ÝÛÝ]ØÛÛ[][š]WØÛÛXÝÎˆ‹ˆ\Ý[˜ÝÚ[—ØÛÛ[][š]WØÛÛXÝÎˆKˆJKˆ‹‘Y˜][Ž™Y˜][

BˆNÂˆ]YÙÜ™YØ]YÜÝ›ÚÙHHÝ\\ŽŽ™[œÙWØÛÛ[][š]WÙÜ˜\Ü›ÞWÜš[™×ÜÝ›ÚÙJ	››ÙJBˆ™^XÝ
˜YÙÜ™YØ]Y›ÞHØ[™Y]\ÈÙY\Hš[™ÈŠNÂˆ\ÜÙ\Ù\HJˆYÙÜ™YØ]YÜÝ›ÚÙK˜ÛÛÜ‹ˆYÝZNŽÛÛÜŒÌŽŽ™œ›ÛWÜ™Ø˜WÝ[›][\YY
MÎLÍËKML
Bˆ
NÂˆ›ÙKœ›ÞWØ[˜ÚÜ—Ù[]WÚYHÛÛYJ]ZYŽ™œ›ÛWÝLLŽ
ÍÊJNÂˆ][˜ÚÜ—ÜÝ›ÚÙHHÝ\\ŽŽ™[œÙWØÛÛ[][š]WÙÜ˜\Ü›ÞWÜš[™×ÜÝ›ÚÙJ	››ÙJBˆ™^XÝ
HÙ[XÝYÙ^H›ÞHÙY\ÈHYÚYÚYš[™ÈŠNÂˆ\ÜÙ\Ù\HJ[˜ÚÜ—ÜÝ›ÚÙK˜ÛÛÜ‹YÝZNŽÛÛÜŒÌŽŽ™œ›ÛWÜ™ØŠKNMKM
JNÂˆ\ÜÙ\Û™HJ[˜ÚÜ—ÜÝ›ÚÙK˜ÛÛÜ‹YÙÜ™YØ]YÜÝ›ÚÙK˜ÛÛÜŠNÂˆ\ÜÙ\JˆÝ\\ŽŽ™[œÙWØÛÛ[][š]WÙÜ˜\Û›ÙWÚÝ™\—Ý^ÝÚ]Ü›ÞWØ[˜ÚÜŠˆ	››ÙKˆÛÛYJ”Þ[]XÈÙ^Hœ›ÚÙ\ˆŠKˆ
Bˆ˜ÛÛZ[œÊˆÜ\˜[šÙY›ÞH[˜ÚÜˆÞ[]XÈÙ^Hœ›ÚÙ\ˆ0­ÈÛÝ\˜ÙKYÜ˜\¸¡¤ˆLÈ¸¡¥ÍL‚ˆ
Bˆ
NÂˆ\ÜÙ\JˆÝ\\ŽŽ™[œÙWØÛÛ[][š]WÙÜ˜\Û›ÙWÚÝ™\—Ý^ÝÚ]Ü›ÞWØ[˜ÚÜŠˆ	››ÙKˆÛÛYJ”Þ[]XÈÙ^Hœ›ÚÙ\ˆŠKˆ
Bˆ˜ÛÛZ[œÊœ›ÞH\Ý[˜ÝÛÛXÝÎˆÈ[]Y\È
HÝ]È[ŠHXÜ›ÜÜÈˆÛÛ[][š]Y\È
ˆÝ]ÈH[ŠHŠBˆ
NÂˆ\ÜÙ\JÝ\\ŽŽ™[œÙWØÛÛ[][š]WÙÜ˜\Û›ÙWÚÝ™\—Ý^
	››ÙJK˜ÛÛZ[œÊÈ›ÞH[]Y\ÈŠJNÂˆ]Ù[˜[]WØ[˜ÚÜˆHÝ\\ŽŽ‘[œÙPÛÛ[][š]QÜ˜\›ÙHÂˆÙ[˜[]WØ[˜ÚÜ—Ü˜[šÎˆÛÛYJŠKˆ‹‘Y˜][Ž™Y˜][

BˆNÂˆ]Ù[˜[]WÜÝ›ÚÙHHÝ\\ŽŽ™[œÙWØÛÛ[][š]WÙÜ˜\Ü›ÞWÜš[™×ÜÝ›ÚÙJ	˜Ù[˜[]WØ[˜ÚÜŠBˆ™^XÝ
œØ[\Y™]ÙY[›™\ÜÈ[˜ÚÜˆÙ]ÈHš\ÚX›Hš[™ÈŠNÂˆ\ÜÙ\Ù\HJˆÙ[˜[]WÜÝ›ÚÙK˜ÛÛÜ‹ˆYÝZNŽÛÛÜŒÌŽŽ™œ›ÛWÜ™ØŠLLKNŒLJBˆ
NÂˆ\ÜÙ\JˆÝ\\ŽŽ™[œÙWØÛÛ[][š]WÙÜ˜\Û›ÙWÚÝ™\—Ý^ÝÚ]Ü›ÞWØ[˜ÚÜŠˆ	˜Ù[˜[]WØ[˜ÚÜ‹ˆ›Û™Kˆ
Bˆ˜ÛÛZ[œÊœØ[\Y\™XÝYX™]ÙY[›™\ÜÈ[˜ÚÜˆ˜[šÈÈŠBˆ
NÂˆB‚ˆÖÝ\ÝBˆ›ˆ]XÝYØÛÛ[][š]WÜ›ÞWØÛÝ[×ÛÛ›WÛÝ\—ØÛÛ[][š]Y\Ê
HÂˆ]]]Ø\ÙHHÝ\\ŽŽ™[[×ØØ\ÙJ
NÂˆØ\ÙK™[]Y\ÈH
‹ŒLŠBˆ›X\
[™^^[Ý]Ù[]J	™›Ü›X]J‘Ü›Ý\Y[X™\ˆÚ[™^HŠK”T”ÓÓˆ‹˜[ÙJJBˆ˜ÛÛXÝ

NÂˆ]YÎˆ™XÏÏˆHØ\ÙK™[]Y\Ëš]\Š
K›X\
[]_[]KšY
K˜ÛÛXÝ

NÂˆ]XZÙWÛ[šÈHœ›ÛKßÝ\\ŽŽ“[šÈÂˆœ›ÛKˆËˆÛÛ›™XÝ[Û—ÚYˆ]ZYŽ›™]×Ý

K×ÜÝš[™Ê
KˆX™[ˆÓÓ•PÕÈ‹š[Ê
Kˆ]NˆÝš[™ÎŽ›™]Ê
KˆÛÛ™šY[˜ÙNˆ‹ˆ\™XÝYˆ˜[ÙKˆ›Ý\ÎˆÝš[™ÎŽ›™]Ê
KˆÛÝ\˜ÙWÛ›Ý\ÎˆÝš[™ÎŽ›™]Ê
KˆÛÝ\˜ÙWÜ™Y™\™[˜ÙNˆÝš[™ÎŽ›™]Ê
Kˆ[™Ù\ÝÜÛÝ\˜ÙNˆ›Û™Kˆ]šX]\Îˆ™XÎŽ›™]Ê
KˆNÂˆØ\ÙK›[šÜË˜ÛX\Š
NÂˆ›ÜˆÝ\[ˆÌHÂˆ›ÜˆY[ˆÝ\‹œÝ\
ÈÂˆ›ÜˆšYÚ[ˆY
ÈK‹œÝ\
ÈÂˆØ\ÙK›[šÜËœ\Ú
XZÙWÛ[šÊYÖÛYKYÖÜšYÚJJNÂˆBˆBˆBˆØ\ÙK›[šÜËœ\Ú
XZÙWÛ[šÊYÖÌ×KYÖÍJJNÂˆØ\ÙK›[šÜËœ\Ú
XZÙWÛ[šÊYÖÌ×KYÖÎJJNÂ‚ˆ]]][˜[\Ú\ÈHÝ\\ŽŽ™]XÝYØÛÛ[][š]WØ[˜[\Ú\Ê	˜Ø\ÙJNÂˆ\ÜÙ\Ù\HJˆ[˜[\Ú\Ë™Ü›Ý\Ëš]\Š
K›X\
™XÎŽ›[ŠK˜ÛÛXÝŽ™XÏÏŠ
KˆÍBˆ
NÂˆ\ÜÙ\Ù\HJ[˜[\Ú\Ëœ›ÞY\Ë›[Š
KJNÂˆ]›ÞHH	˜[˜[\Ú\Ëœ›ÞY\ÖÌNÂˆ\ÜÙ\Ù\HJ›ÞK™[]WÚYYÖÌ×JNÂˆ\ÜÙ\Ù\HJ›ÞK™\Ý[˜ÝØÛÛ[][š]WØÛÛXÝËŠNÂˆ\ÜÙ\Ù\HJ›ÞK™\Ý[˜ÝÛ™ZYÚ›Ü—Ù[]Y\ËJNÂˆ\ÜÙ\Ù\HJ›ÞK™\Ý[˜ÝÛÝ]ØÛÛ[][š]WØÛÛXÝËŠNÂˆ\ÜÙ\Ù\HJ›ÞK™\Ý[˜ÝÚ[—ØÛÛ[][š]WØÛÛXÝËŠNÂˆ\ÜÙ\Ù\HJ›ÞK™\Ý[˜ÝÛÝ]Û™ZYÚ›Ü—Ù[]Y\ËJNÂˆ\ÜÙ\Ù\HJ›ÞK™\Ý[˜ÝÚ[—Û™ZYÚ›Ü—Ù[]Y\ËJNÂˆ\ÜÙ\Ù\HJ›ÞKœ\XÚ\][Û—ØÛÙY™šXÚY[ÛZ[KMŒ
NÂˆ\ÜÙ\J›ÞK˜™]ÙY[›™\Ü×Û˜[›Èˆ
NÂˆ\ÜÙ\J›ÞK™\™XÝYØ™]ÙY[›™\Ü×Û˜[›Èˆ
NÂˆ\ÜÙ\Ù\HJ›ÞKœ™[][ÛœÚ\Ü™XÛÜ™ØÛÝ[JNÂˆ\ÜÙ\Ù\HJ[˜[\Ú\Ë˜™]ÙY[›™\Ü×ÜÛÝ\˜ÙWØÛÝ[Ø\ÙK™[]Y\Ë›[Š
JNÂ‚ˆËÈH›ÙXÝ[Ûˆ[˜[\Ú\ÈÛÜšÙ\ˆ™\\™\ÈÜ˜\ÛÛÜ™[˜]\È™Y›Ü™BˆËÈ[™[™ÈHÛ˜\ÚÝÈH][ÝY[™[™\™\‹ˆZ\œ›Üˆ]ÝYÙBˆËÈ\™HÛÈ\È\ÜÙ\[Ûˆ^\˜Ú\Ù\ÈHÛÛ\]H]XÝYX[˜[\Ú\ÂˆËÈÈÛÛ\™\ÜÙY[›ÙH]˜]\ˆ[ˆ[ˆ[œ™[™\˜X›H˜\™HÛ˜\ÚÝ‚ˆ[˜[\Ú\Ëœ][ÝY[ÜÜÚ][ÛœÈHÝ\\ŽŽ˜ÛÛ[][š]WÜ][ÝY[Û^[Ý]
	˜[˜[\Ú\ÊNÂˆ[˜[\Ú\ËšY\˜\˜ÚWÜÜÚ][ÛœÈHÝ\\ŽŽ˜ÛÛ[][š]WÚY\˜\˜ÚWÜ][ÝY[Û^[Ý]
	˜[˜[\Ú\ÊNÂ‚ˆ]][ÝY[HÝ\\ŽŽ™[œÙWØÛÛ[][š]WÙÜ˜\ÛÝ™\šY]Êˆ	˜[˜[\Ú\ËˆYÝZNŽ”™XÝŽ™œ›ÛWÛZ[—ÜÚ^™JYÝZNŽ”ÜÌŽŽ–‘T“ËYÝZNŽ™XÌŠWÍŒLŒ
JKˆKŒˆYÝZNŽ•™XÌŽŽ–‘T“Ëˆˆˆ
NÂˆ]›ÞWÛ›ÙHH][ÝY[ˆ››Ù\Âˆš]\Š
Bˆ™š[™
›Ù_›ÙKœ›ÞWØ[˜ÚÜ—Ù[]WÚYOHÛÛYJ›ÞK™[]WÚY
JBˆ™^XÝ
™]XÝYœ›ÚÙ\ˆÝ\š]™\È[ÈHÛÛ\™\ÜÙYÜÛÙÞHÜ˜\ŠNÂˆ\ÜÙ\Ù\HJˆ›ÞWÛ›ÙKœ›ÞWØ[˜ÚÜ—ØÛÛXÝËˆÛÛYJÝ\\ŽŽ”›ÞP[˜ÚÜÛÛXÝÝ[[X\žHÂˆ\Ý[˜ÝÛ™ZYÚ›Ü—Ù[]Y\Îˆ›ÞK™\Ý[˜ÝÛ™ZYÚ›Ü—Ù[]Y\Ëˆ\Ý[˜ÝÛÝ]Û™ZYÚ›Ü—Ù[]Y\Îˆ›ÞK™\Ý[˜ÝÛÝ]Û™ZYÚ›Ü—Ù[]Y\Ëˆ\Ý[˜ÝÚ[—Û™ZYÚ›Ü—Ù[]Y\Îˆ›ÞK™\Ý[˜ÝÚ[—Û™ZYÚ›Ü—Ù[]Y\Ëˆ\Ý[˜ÝØÛÛ[][š]WØÛÛXÝÎˆ›ÞK™\Ý[˜ÝØÛÛ[][š]WØÛÛXÝËˆ\Ý[˜ÝÛÝ]ØÛÛ[][š]WØÛÛXÝÎˆ›ÞK™\Ý[˜ÝÛÝ]ØÛÛ[][š]WØÛÛXÝËˆ\Ý[˜ÝÚ[—ØÛÛ[][š]WØÛÛXÝÎˆ›ÞK™\Ý[˜ÝÚ[—ØÛÛ[][š]WØÛÛXÝËˆJKˆHÜ˜\›ÙH™]Z[œÈÛÛ\]Y\Ý[˜Ý›ÞHÛÛXÝÈ‚ˆ
NÂˆ\ÜÙ\JˆÝ\\ŽŽ™[œÙWØÛÛ[][š]WÙÜ˜\Û›ÙWÚÝ™\—Ý^ÝÚ]Ü›ÞWØ[˜ÚÜŠˆ›ÞWÛ›ÙKˆÛÛYJ‘Ü›Ý\Y[X™\ˆÈŠKˆ
Bˆ˜ÛÛZ[œÊœ›ÞH\Ý[˜ÝÛÛXÝÎˆH[]Y\È
HÝ]ÈH[ŠHXÜ›ÜÜÈˆÛÛ[][š]Y\È
ˆÝ]Èˆ[ŠHŠKˆHÜ˜\Ý™\ˆ™\Ù\™\ÈH]XÝYœ›ÚÙ\‰ÜÈ\™XÝYÛÛXÝÛÝ[È‚ˆ
NÂ‚ˆ]]]™\X]YÜ™XÛÜ™×ØØ\ÙHHØ\ÙK˜ÛÛ™J
NÂˆ]™\X]YÛ[šÈH™\X]YÜ™XÛÜ™×ØØ\ÙBˆ›[šÜÂˆš]\Š
Bˆ™š[™
[šß[šË™œ›ÛHOHYÖÌ×H	‰ˆ[šËÈOHYÖÍJBˆ[Ü˜\

Bˆ˜ÛÛ™J
NÂˆ›ÜˆÈ[ˆ‹ŒLÂˆ™\X]YÜ™XÛÜ™×ØØ\ÙK›[šÜËœ\Ú
™\X]YÛ[šË˜ÛÛ™J
JNÂˆBˆ]™\X]YÜ™XÛÜ™×Ø[˜[\Ú\ÈHÝ\\ŽŽ™]XÝYØÛÛ[][š]WØ[˜[\Ú\Ê	œ™\X]YÜ™XÛÜ™×ØØ\ÙJNÂˆ\ÜÙ\Ù\HJ™\X]YÜ™XÛÜ™×Ø[˜[\Ú\Ë™Ü›Ý\Ë[˜[\Ú\Ë™Ü›Ý\ÊNÂˆ]™\X]YÜ›ÞHH™\X]YÜ™XÛÜ™×Ø[˜[\Ú\Âˆœ›ÞY\Âˆš]\Š
Bˆ™š[™
›Þ_›ÞK™[]WÚYOHYÖÌ×JBˆ[Ü˜\

NÂˆ\ÜÙ\J™\X]YÜ›ÞK™\Ý[˜ÝØÛÛ[][š]WØÛÛXÝÈˆ
NÂˆ\ÜÙ\Ù\HJ™\X]YÜ›ÞK™\Ý[˜ÝÛ™ZYÚ›Ü—Ù[]Y\ËJNÂˆ\ÜÙ\Ù\HJ™\X]YÜ›ÞK˜™]ÙY[›™\Ü×Û˜[›Ë›ÞK˜™]ÙY[›™\Ü×Û˜[›ÊNÂˆ\ÜÙ\Ù\HJˆ™\X]YÜ›ÞK™\™XÝYØ™]ÙY[›™\Ü×Û˜[›Ëˆ›ÞK™\™XÝYØ™]ÙY[›™\Ü×Û˜[›Âˆ
NÂˆ\ÜÙ\Ù\HJ™\X]YÜ›ÞKœ™[][ÛœÚ\Ü™XÛÜ™ØÛÝ[MJNÂˆB‚ˆÖÝ\ÝBˆ›ˆ\™XÝYÜ›ÞWÚ[™[ÜžWÙ\Ý[™ÝZ\Ú\×ÛÝ]›Ý[™Ø[™Ú[˜›Ý[™Øœ›ÚÙ\œÊ
HÂˆ][]Y\Îˆ™XÏÏˆH
‹ŒLŠBˆ›X\
[™^
]ZYŽ™œ›ÛWÝLLŽ
[™^
ÈJK›Ü›X]J‘[]HÚ[™^HŠJJBˆ˜ÛÛXÝ

NÂˆ]YÎˆ™XÏÏˆH[]Y\Ëš]\Š
K›X\

YÊ_
šY
K˜ÛÛXÝ

NÂˆ]]][šÜÈH™XÎŽ›™]Ê
NÂˆ›ÜˆÝ\[ˆÌHÂˆ›ÜˆY[ˆÝ\‹œÝ\
ÈÂˆ›ÜˆšYÚ[ˆY
ÈK‹œÝ\
ÈÂˆ[šÜËœ\Ú

YÖÛYKYÖÜšYÚK˜[ÙJJNÂˆBˆBˆBˆ[šÜË™^[™
ÊYÖÌ×KYÖÍKYJK
YÖÌ×KYÖÎKYJWJNÂˆ]Ý]ÛÚ[™ÈHÝ\\ŽŽ™]XÝYØÛÛ[][š]WØ[˜[\Ú\×ÜÛ˜\ÚÝ
	™[]Y\Ë	›[šÜÊNÂˆ\ÜÙ\Ù\HJˆÝ]ÛÚ[™Ë™Ü›Ý\Ëš]\Š
K›X\
™XÎŽ›[ŠK˜ÛÛXÝŽ™XÏÏŠ
KˆÍBˆ
NÂˆ]œ›ÚÙ\ˆHÝ]ÛÚ[™Âˆœ›ÞY\Âˆš]\Š
Bˆ™š[™
›Þ_›ÞK™[]WÚYOHYÖÌ×JBˆ™^XÝ
HÝ]›Ý[™œ›ÚÙ\ˆ™XXÚ\ÈÛÈÝ\ˆÛÛ[][š]Y\ÈŠNÂˆ\ÜÙ\Ù\HJœ›ÚÙ\‹™\Ý[˜ÝÛÝ]ØÛÛ[][š]WØÛÛXÝËŠNÂˆ\ÜÙ\Ù\HJœ›ÚÙ\‹™\Ý[˜ÝÚ[—ØÛÛ[][š]WØÛÛXÝË
NÂˆ\ÜÙ\Ù\HJœ›ÚÙ\‹™\Ý[˜ÝÛÝ]Û™ZYÚ›Ü—Ù[]Y\ËJNÂˆ\ÜÙ\Ù\HJœ›ÚÙ\‹™\Ý[˜ÝÚ[—Û™ZYÚ›Ü—Ù[]Y\ËÊNÂ‚ˆ]™]™\œÙYÛ[šÜÎˆ™XÏÏˆH[šÜÂˆš]\Š
Bˆ›X\
	Šœ›ÛKË\™XÝY
_ÂˆYˆ\™XÝYÂˆ
Ëœ›ÛK\™XÝY
BˆH[ÙHÂˆ
œ›ÛKË\™XÝY
BˆBˆJBˆ˜ÛÛXÝ

NÂˆ][˜ÛÛZ[™ÈHÝ\\ŽŽ™]XÝYØÛÛ[][š]WØ[˜[\Ú\×ÜÛ˜\ÚÝ
	™[]Y\Ë	œ™]™\œÙYÛ[šÜÊNÂˆ]ÛÛXÝÜˆH[˜ÛÛZ[™Âˆœ›ÞY\Âˆš]\Š
Bˆ™š[™
›Þ_›ÞK™[]WÚYOHYÖÌ×JBˆ™^XÝ
H˜[œÜÜÙYœ›ÚÙ\ˆ™XÙZ]™\Èœ›ÛHÛÈÝ\ˆÛÛ[][š]Y\ÈŠNÂˆ\ÜÙ\Ù\HJÛÛXÝÜ‹™\Ý[˜ÝÛÝ]ØÛÛ[][š]WØÛÛXÝË
NÂˆ\ÜÙ\Ù\HJÛÛXÝÜ‹™\Ý[˜ÝÚ[—ØÛÛ[][š]WØÛÛXÝËŠNÂˆ\ÜÙ\Ù\HJÛÛXÝÜ‹™\Ý[˜ÝÛÝ]Û™ZYÚ›Ü—Ù[]Y\ËÊNÂˆ\ÜÙ\Ù\HJÛÛXÝÜ‹™\Ý[˜ÝÚ[—Û™ZYÚ›Ü—Ù[]Y\ËJNÂˆ\ÜÙ\Ù\HJˆœ›ÚÙ\‹˜™]ÙY[›™\Ü×Û˜[›ËÛÛXÝÜ‹˜™]ÙY[›™\Ü×Û˜[›Ëˆ[™\™XÝY™]ÙY[›™\ÜÈ™[XZ[œÈ[ˆ[™\[™[ÝXÝ\˜[YX\Ý\™H‚ˆ
NÂˆB‚ˆÖÝ\ÝBˆ›ˆÚÜ\ÝÜ]ÚYÛ›Ü™\×Ü™[][ÛœÚ\×ÝÚ]ÛZ\ÜÚ[™×Ù[™Ú[Ê
HÂˆ]]]Ø\ÙHHÝ\\ŽŽ™[[×ØØ\ÙJ
NÂˆ][]Y\ÈH™XÈVÂˆ^[Ý]Ù[]J”Ý\‹”T”ÓÓˆ‹˜[ÙJKˆ^[Ý]Ù[]J“ZYH‹”T”ÓÓˆ‹˜[ÙJKˆ^[Ý]Ù[]J‘ÛØ[‹“Ô‘ÐS’VUSÓˆ‹˜[ÙJKˆNÂˆ]Ý\H[]Y\ÖÌKšYÂˆ]ZYHH[]Y\ÖÌWKšYÂˆ]ÛØ[H[]Y\ÖÌ—KšYÂˆ]Z\ÜÚ[™ÈH]ZYŽ›™]×Ý

NÂˆØ\ÙK™[]Y\ÈH[]Y\ÎÂˆ][šÈHœ›ÛKËÛÛ™šY[˜Ù_Ý\\ŽŽ“[šÈÂˆœ›ÛKˆËˆÛÛ›™XÝ[Û—ÚYˆ]ZYŽ›™]×Ý

K×ÜÝš[™Ê
KˆX™[ˆÓÓ•PÕÈ‹š[Ê
Kˆ]NˆÝš[™ÎŽ›™]Ê
KˆÛÛ™šY[˜ÙKˆ\™XÝYˆYKˆ›Ý\ÎˆÝš[™ÎŽ›™]Ê
KˆÛÝ\˜ÙWÛ›Ý\ÎˆÝš[™ÎŽ›™]Ê
KˆÛÝ\˜ÙWÜ™Y™\™[˜ÙNˆÝš[™ÎŽ›™]Ê
Kˆ[™Ù\ÝÜÛÝ\˜ÙNˆ›Û™Kˆ]šX]\Îˆ™XÎŽ›™]Ê
KˆNÂˆØ\ÙK›[šÜÈH™XÈVÛ[šÊÝ\Z\ÜÚ[™ËŠK[šÊZ\ÜÚ[™ËÛØ[ŠWNÂ‚ˆ\ÜÙ\JˆÝ\\ŽŽœÚÜ\ÝÜ]
	˜Ø\ÙKÝ\ÛØ[˜[ÙKÝ\\ŽŽ”][YQ›ÝÎŽ[žK›Û™K
Bˆš\×Û›Û™J
Bˆ
NÂ‚ˆØ\ÙK›[šÜÂˆ™^[™
Û[šÊÝ\ZYKÊK[šÊZYKÛØ[ÊWJNÂˆ\ÜÙ\Ù\HJˆÝ\\ŽŽœÚÜ\ÝÜ]
	˜Ø\ÙKÝ\ÛØ[˜[ÙKÝ\\ŽŽ”][YQ›ÝÎŽ[žK›Û™K
KˆÛÛYJ
™XÈVÜÝ\ZYKÛØ[K™XÈVÌ‹×JJKˆ
NÂ‚ˆËÈÛÛ™šY[˜ÙH\È[ˆ]šY[˜ÙH\Ü^H]™[›ÝH]ÛÜÝˆBˆËÈÝËXÛÛ™šY[˜ÙHÛ™KZÜYÙHÚ[œÈÝ™\ˆHÛÈYÚXÛÛ™šY[˜ÙHÜË‚ˆØ\ÙK›[šÜËœ\Ú
[šÊÝ\ÛØ[JJNÂˆ]Ý×ØÛÛ™šY[˜ÙWÙ\™XÝBˆÝ\\ŽŽœÚÜ\ÝÜ]
	˜Ø\ÙKÝ\ÛØ[˜[ÙKÝ\\ŽŽ”][YQ›ÝÎŽ[žK›Û™JNÂˆ\ÜÙ\Ù\HJÝ×ØÛÛ™šY[˜ÙWÙ\™XÝÛÛYJ
™XÈVÜÝ\ÛØ[K™XÈVÍJJJNÂˆØ\ÙK›[šÜÖÍK˜ÛÛ™šY[˜ÙHHÎÂˆ\ÜÙ\Ù\HJˆÝ\\ŽŽœÚÜ\ÝÜ]
	˜Ø\ÙKÝ\ÛØ[˜[ÙKÝ\\ŽŽ”][YQ›ÝÎŽ[žK›Û™K
KˆÝ×ØÛÛ™šY[˜ÙWÙ\™XÝˆ˜Ú[™Ú[™ÈÛÛ™šY[˜ÙHÙ\È›ÝÚ[™ÙH[š]ZÜÚÜ\Ý]ÛÜÝ‚ˆ
NÂˆB‚ˆÖÝ\ÝBˆ›ˆ[˜[\Ú\×ÜXÚÙ]Ü™YXÝ×ØžWÙY˜][Ø[™Ù^Ü×ÜÙ[XÝYØÚ\ÝÚ]Ý]ÛÝ™\Üš]J
HÂˆ]›ÛÝBˆÝŽ™[ŽŽ[\Ù\Š
Kš›Ú[Š›Ü›X]J˜\˜Ú[›ÝX›ÛÚË\XÚÙ]]\Ý^ßH‹]ZYŽ›™]×Ý

JJNÂˆÝŽ™œÎŽ˜Ü™X]WÙ\Š	œ›ÛÝ
K™^XÝ
˜Ü™X]H\ÛÛ]YXÚÙ]š^\™H\™XÝÜžHŠNÂˆ]Ø\ÙWÜ]H›ÛÝš›Ú[Š˜Ø\ÙKšœÛÛˆŠNÂˆ]]]Ø\ÙHHÝ\\ŽŽ™[[×ØØ\ÙJ
NÂˆØ\ÙK]HH”’UUHÐTÑHUH‹š[Ê
NÂˆØ\ÙK˜XÝ]™WØÚ\Ý]HH”’UUHÒT•UH‹š[Ê
NÂˆØ\ÙK˜Ú\ØÛÛÜ™[˜]WØ›Ý[™ÈHÛÛYJËNŒMŒLŒŒŒJNÂˆØ\ÙK›[šÜÖÌK˜ÛÛ›™XÝ[Û—ÚYH”’UUHÓÓ“‘PÕSÓˆQ‹š[Ê
NÂˆØ\ÙK›[šÜÖÌKœÛÝ\˜ÙWÜ™Y™\™[˜ÙHH”’UUHU’QSÑH™Y™\™[˜ÙOˆ‹š[Ê
NÂˆØ\ÙK›[šÜÖÌK››Ý\ÈH”’UUHSSTÕ“ÕH‹š[Ê
NÂ‚ˆ][\›˜]WØÚ\ÚYH]ZYŽ›™]×Ý

NÂˆØ\ÙK˜Ú\ÝXœËœ\Ú
Ú\ØÝ[Y[ÂˆYˆ[\›˜]WØÚ\ÚYˆ]Nˆ[\›˜]H
ŠÚ\
Š—ˆÈ[š™XÝYXY[™È‹š[Ê
Kˆ›ÛÛNˆKŒˆ[ŽˆÌŒŒKˆÛÛÜ™[˜]WØ›Ý[™ÎˆÛÛYJÌWÌŒ—ÌŒ×ÌŒÌŒJKˆ[]Y\Îˆ™XÈVÞÂˆ]]][]HH^[Ý]Ù[]JST“UHS•UH‹“Ü™Ø[š^˜][Ûˆ‹˜[ÙJNÂˆ[]KžH—ÌŒÂˆ[]KžHH×ÌŒÂˆ[]BˆWKˆ[šÜÎˆ™XÎŽ›™]Ê
KˆX™[Îˆ™XÎŽ›™]Ê
Kˆ[\]WÚYˆ›Û™KˆJNÂˆ]Ø\ÙWØ™Y›Ü™HHÙ\™WÚœÛÛŽŽ×Ý™X×Ü™]J	˜Ø\ÙJK™^XÝ
œÙ\šX[^™HXÚÙ]Ø\ÙHŠNÂˆÝŽ™œÎŽÜš]J	˜Ø\ÙWÜ]	˜Ø\ÙWØ™Y›Ü™JK™^XÝ
Üš]HXÚÙ]ÛÝ\˜ÙHØ\ÙHŠNÂ‚ˆ]™YXÝYÙ\ˆH›ÛÝš›Ú[Šœ™YXÝYŠNÂˆ^ÜØ[˜[\Ú\×ÜXÚÙ]ØÛJˆ	˜Ø\ÙWÜ]×ÜÝš[™×ÛÜÜÞJ
Kˆ	œ™YXÝYÙ\‹×ÜÝš[™×ÛÜÜÞJ
Kˆ›Û™Kˆ[˜[\Ú\ÔXÚÙ]\ØÛÜÝ\™NŽ™Y˜][

KˆYKˆ
Bˆ™^XÝ
™^Üš]˜XÞKYY˜][XÚÙ]ŠNÂˆ]™YXÝYÜ™\ÜHÝŽ™œÎŽœ™XYÝ×ÜÝš[™Ê™YXÝYÙ\‹š›Ú[Š™š[™[™Ë›YŠJBˆ™^XÝ
œ™XYš]˜XÞKYY˜][™\ÜŠNÂˆ]™YXÝYÜÝ™ÈHÝŽ™œÎŽœ™XYÝ×ÜÝš[™Ê™YXÝYÙ\‹š›Ú[Š›™]ÛÜšËœÝ™ÈŠJBˆ™^XÝ
œ™XYš]˜XÞKYY˜][™]ÛÜšÈŠNÂˆ›Üˆš]˜]WÝ˜[YH[ˆÂˆ”’UUHÐTÑHUH‹ˆ”’UUHÒT•UH‹ˆ]™\žH›ÝØ[ˆ‹ˆ‘T‘PÕÔˆÑˆ‹ˆ”’UUHÓÓ“‘PÕSÓˆQ‹ˆ”’UUHU’QSÑH‹ˆ”’UUHSSTÕ“ÕH‹ˆHÂˆ\ÜÙ\Jˆ\™YXÝYÜ™\Ü˜ÛÛZ[œÊš]˜]WÝ˜[YJKˆœ™\Ü\ØÛÜÙYÜš]˜]WÝ˜[Y_H‚ˆ
NÂˆ\ÜÙ\Jˆ\™YXÝYÜÝ™Ë˜ÛÛZ[œÊš]˜]WÝ˜[YJKˆ”Õ‘È\ØÛÜÙYÜš]˜]WÝ˜[Y_H‚ˆ
NÂˆBˆ\ÜÙ\J™YXÝYÜ™\Ü˜ÛÛZ[œÊÚ\ˆ™YXÝYŠJNÂˆ\ÜÙ\J™YXÝYÜÝ™Ë˜ÛÛZ[œÊ”™[][ÛœÚ\HŠJNÂˆ\ÜÙ\J\™YXÝYÜÝ™Ë˜ÛÛZ[œÊY]Y]HŠJNÂ‚ˆ]Ù[XÝYÙ\ˆH›ÛÝš›Ú[ŠœÙ[XÝYŠNÂˆ]\ØÛÜÝ\™HH[˜[\Ú\ÔXÚÙ]\ØÛÜÝ\™HÂˆ˜[Y\ÎˆYKˆ™[][ÛœÚ\ÛX™[ÎˆYKˆYÎˆYKˆ]šY[˜ÙWÜ™Y™\™[˜Ù\ÎˆYKˆNÂˆ^ÜØ[˜[\Ú\×ÜXÚÙ]ØÛJˆ	˜Ø\ÙWÜ]×ÜÝš[™×ÛÜÜÞJ
Kˆ	œÙ[XÝYÙ\‹×ÜÝš[™×ÛÜÜÞJ
KˆÛÛYJ	˜[\›˜]WØÚ\ÚY×ÜÝš[™Ê
JKˆ\ØÛÜÝ\™KˆYKˆ
Bˆ™^XÝ
™^ÜÙ[XÝYÚ\Ú]^XÚ]\ØÛÜÝ\™\ÈŠNÂˆ]Ù[XÝYÜ™\ÜHÝŽ™œÎŽœ™XYÝ×ÜÝš[™ÊÙ[XÝYÙ\‹š›Ú[Š™š[™[™Ë›YŠJBˆ™^XÝ
œ™XYÙ[XÝYÚ\™\ÜŠNÂˆ]Ù[XÝYÜÝ™ÈHÝŽ™œÎŽœ™XYÝ×ÜÝš[™ÊÙ[XÝYÙ\‹š›Ú[Š›™]ÛÜšËœÝ™ÈŠJBˆ™^XÝ
œ™XYÙ[XÝYÚ\™]ÛÜšÈŠNÂˆ\ÜÙ\JÙ[XÝYÜ™\Ü˜ÛÛZ[œÊÚ\ˆ[\›˜]HŠJNÂˆ\ÜÙ\J\Ù[XÝYÜ™\Ü˜ÛÛZ[œÊˆVÈŠJNÂˆ\ÜÙ\J\Ù[XÝYÜ™\Ü˜ÛÛZ[œÊØÜš\ŠJNÂˆ\ÜÙ\JÙ[XÝYÜ™\Ü˜ÛÛZ[œÊ‘[]Y\ÎˆHŠJNÂˆ\ÜÙ\JÙ[XÝYÜ™\Ü˜ÛÛZ[œÊ”™[][ÛœÚ\™XÛÜ™ÎˆÝ[ŠJNÂˆ\ÜÙ\JÙ[XÝYÜÝ™Ë˜ÛÛZ[œÊST“UHS•UHŠJNÂˆ\ÜÙ\JÙ[XÝYÜÝ™Ë˜ÛÛZ[œÊ˜ÞWŒŒˆÞOWŒˆŠJNÂˆ\ÜÙ\J\Ù[XÝYÜÝ™Ë˜ÛÛZ[œÊ]™\žH›ÝØ[ˆŠJNÂˆ\ÜÙ\J\Ù[XÝYÜÝ™Ë˜ÛÛZ[œÊ”’UUHU’QSÑHŠJNÂ‚ˆ]Ø[YWØÚ\Ù\ˆH›ÛÝš›Ú[ŠœØ[YKXÚ\ŠNÂˆ^ÜØ[˜[\Ú\×ÜXÚÙ]ØÛJˆ	˜Ø\ÙWÜ]×ÜÝš[™×ÛÜÜÞJ
Kˆ	œØ[YWØÚ\Ù\‹×ÜÝš[™×ÛÜÜÞJ
Kˆ›Û™Kˆ\ØÛÜÝ\™Kˆ˜[ÙKˆ
Bˆ™^XÝ
™^ÜXÝ]™HÚ\Ú]\ØÛÜÝ\™\ÈŠNÂˆ]Ø[YWØÚ\ÜÝ™ÈHÝŽ™œÎŽœ™XYÝ×ÜÝš[™ÊØ[YWØÚ\Ù\‹š›Ú[Š›™]ÛÜšËœÝ™ÈŠJK[Ü˜\

NÂˆ]™\X]YÙ\ˆH›ÛÝš›Ú[Šœ™\X]YŠNÂˆ^ÜØ[˜[\Ú\×ÜXÚÙ]ØÛJˆ	˜Ø\ÙWÜ]×ÜÝš[™×ÛÜÜÞJ
Kˆ	œ™\X]YÙ\‹×ÜÝš[™×ÛÜÜÞJ
Kˆ›Û™Kˆ\ØÛÜÝ\™Kˆ˜[ÙKˆ
Bˆ™^XÝ
œ™\X]]\›Z[š\ÝXÈ^ÜŠNÂˆ\ÜÙ\Ù\HJˆØ[YWØÚ\ÜÝ™ËˆÝŽ™œÎŽœ™XYÝ×ÜÝš[™Ê™\X]YÙ\‹š›Ú[Š›™]ÛÜšËœÝ™ÈŠJK[Ü˜\

Bˆ
NÂ‚ˆÖØÙ™Ê[š^
WBˆÂˆÝŽ›ÜÎŽ[š^Ž™œÎŽœÞ[[[šÊ›ÛÝš›Ú[Š›Z\ÜÚ[™Ë]\™Ù]ŠK›ÛÝš›Ú[Š˜œ›ÚÙ[‹\Þ[[[šÈŠJBˆ[Ü˜\

NÂˆ]\œ›ÜˆH^ÜØ[˜[\Ú\×ÜXÚÙ]ØÛJˆ	˜Ø\ÙWÜ]×ÜÝš[™×ÛÜÜÞJ
Kˆ	œ›ÛÝš›Ú[Š˜œ›ÚÙ[‹\Þ[[[šÈŠK×ÜÝš[™×ÛÜÜÞJ
Kˆ›Û™Kˆ[˜[\Ú\ÔXÚÙ]\ØÛÜÝ\™NŽ™Y˜][

Kˆ˜[ÙKˆ
Bˆ™^XÝÙ\œŠ˜œ›ÚÙ[ˆÞ[[[šÈ\Ý[˜][Ûˆ™Z™XÝYŠNÂˆ\ÜÙ\J\œ›Ü‹˜ÛÛZ[œÊ˜[™XYH^\ÝÈŠJNÂˆB‚ˆ]ØØÝ\YYÙ\ˆH›ÛÝš›Ú[Š›ØØÝ\YYŠNÂˆÝŽ™œÎŽ˜Ü™X]WÙ\Š	›ØØÝ\YYÙ\ŠK™^XÝ
˜Ü™X]HØØÝ\YY\Ý[˜][ÛˆŠNÂˆÝŽ™œÎŽÜš]JØØÝ\YYÙ\‹š›Ú[ŠœÙ[[™[ŠKšÙY\ŠK™^XÝ
Üš]HÙ[[™[ŠNÂˆ]\œ›ÜˆH^ÜØ[˜[\Ú\×ÜXÚÙ]ØÛJˆ	˜Ø\ÙWÜ]×ÜÝš[™×ÛÜÜÞJ
Kˆ	›ØØÝ\YYÙ\‹×ÜÝš[™×ÛÜÜÞJ
Kˆ›Û™Kˆ[˜[\Ú\ÔXÚÙ]\ØÛÜÝ\™NŽ™Y˜][

Kˆ˜[ÙKˆ
Bˆ™^XÝÙ\œŠ™^\Ý[™ÈÝ]]\™XÝÜžH]\Ý™H™Z™XÝYŠNÂˆ\ÜÙ\J\œ›Ü‹˜ÛÛZ[œÊ˜[™XYH^\ÝÈŠJNÂˆ\ÜÙ\Ù\HJˆÝŽ™œÎŽœ™XY
ØØÝ\YYÙ\‹š›Ú[ŠœÙ[[™[ŠJK[Ü˜\

KˆˆšÙY\‚ˆ
NÂˆ\ÜÙ\Ù\HJÝŽ™œÎŽœ™XY
	˜Ø\ÙWÜ]
K[Ü˜\

KØ\ÙWØ™Y›Ü™JNÂˆÖØÙ™Ê[š^
WBˆÂˆ\ÙHÝŽ›ÜÎŽ[š^Ž™œÎŽ”\›Z\ÜÚ[ÛœÑ^Âˆ\ÜÙ\Ù\HJˆÝŽ™œÎŽ›Y]Y]J	œ™YXÝYÙ\ŠBˆ[Ü˜\

Bˆœ\›Z\ÜÚ[ÛœÊ
Bˆ›[ÙJ
Bˆ	ˆÍÍÍËˆÍÌˆ
NÂˆ\ÜÙ\Ù\HJˆÝŽ™œÎŽ›Y]Y]J™YXÝYÙ\‹š›Ú[Š™š[™[™Ë›YŠJBˆ[Ü˜\

Bˆœ\›Z\ÜÚ[ÛœÊ
Bˆ›[ÙJ
Bˆ	ˆÍÍÍËˆÍŒˆ
NÂˆ\ÜÙ\Ù\HJˆÝŽ™œÎŽ›Y]Y]J™YXÝYÙ\‹š›Ú[Š›™]ÛÜšËœÝ™ÈŠJBˆ[Ü˜\

Bˆœ\›Z\ÜÚ[ÛœÊ
Bˆ›[ÙJ
Bˆ	ˆÍÍÍËˆÍŒˆ
NÂˆBˆ][XšYÝ[Ý\×ÚYH]ZYŽ›™]×Ý

NÂˆØ\ÙK˜Ú\ÝXœËœ\Ú
Ú\ØÝ[Y[ÂˆYˆ[XšYÝ[Ý\×ÚYˆ]Nˆ[\›˜]H
ŠÚ\
Š—ˆÈ[š™XÝYXY[™È‹š[Ê
Kˆ›ÛÛNˆKŒˆ[ŽˆÌŒŒKˆÛÛÜ™[˜]WØ›Ý[™Îˆ›Û™Kˆ[]Y\Îˆ™XÎŽ›™]Ê
Kˆ[šÜÎˆ™XÎŽ›™]Ê
KˆX™[Îˆ™XÎŽ›™]Ê
Kˆ[\]WÚYˆ›Û™KˆJNÂˆ][XšYÝ[Ý\×Ü]H›ÛÝš›Ú[Š˜[XšYÝ[Ý\ËšœÛÛˆŠNÂˆÝŽ™œÎŽÜš]J	˜[XšYÝ[Ý\×Ü]Ù\™WÚœÛÛŽŽ×Ý™XÊ	˜Ø\ÙJK[Ü˜\

JK[Ü˜\

NÂˆ]\œ›ÜˆH^ÜØ[˜[\Ú\×ÜXÚÙ]ØÛJˆ	˜[XšYÝ[Ý\×Ü]×ÜÝš[™×ÛÜÜÞJ
Kˆ	œ›ÛÝš›Ú[Š˜[XšYÝ[Ý\Ë[Ý]]ŠK×ÜÝš[™×ÛÜÜÞJ
KˆÛÛYJ[\›˜]H
ŠÚ\
Š—ˆÈ[š™XÝYXY[™ÈŠKˆ[˜[\Ú\ÔXÚÙ]\ØÛÜÝ\™NŽ™Y˜][

Kˆ˜[ÙKˆ
Bˆ™^XÝÙ\œŠ˜[XšYÝ[Ý\È]H™Z™XÝYŠNÂˆ\ÜÙ\J\œ›Ü‹˜ÛÛZ[œÊ˜[XšYÝ[Ý\ÈŠJNÂˆ]]]X[›Ü›YYHØ\ÙK˜ÛÛ™J
NÂˆX[›Ü›YY›[šÜËœ\Ú
Ý\\ŽŽ“[šÈÂˆœ›ÛNˆ]ZYŽ›™]×Ý

KˆÎˆX[›Ü›YY™[]Y\ÖÌKšYˆÛÛ›™XÝ[Û—ÚYˆÝš[™ÎŽ›™]Ê
KˆX™[ˆ›Z\ÜÚ[™È[™Ú[‹š[Ê
Kˆ]NˆÝš[™ÎŽ›™]Ê
KˆÛÛ™šY[˜ÙNˆKˆ\™XÝYˆ˜[ÙKˆ›Ý\ÎˆÝš[™ÎŽ›™]Ê
KˆÛÝ\˜ÙWÛ›Ý\ÎˆÝš[™ÎŽ›™]Ê
KˆÛÝ\˜ÙWÜ™Y™\™[˜ÙNˆÝš[™ÎŽ›™]Ê
Kˆ[™Ù\ÝÜÛÝ\˜ÙNˆ›Û™Kˆ]šX]\Îˆ™XÎŽ›™]Ê
KˆJNÂˆ]X[›Ü›YYÜ]H›ÛÝš›Ú[Š›X[›Ü›YYšœÛÛˆŠNÂˆÝŽ™œÎŽÜš]J	›X[›Ü›YYÜ]Ù\™WÚœÛÛŽŽ×Ý™XÊ	›X[›Ü›YY
K[Ü˜\

JK[Ü˜\

NÂˆ]Z\ÜÚ[™×ÛÝ]]H›ÛÝš›Ú[Š›Z\ÜÚ[™Ë[Ý]]ŠNÂˆ]\œ›ÜˆH^ÜØ[˜[\Ú\×ÜXÚÙ]ØÛJˆ	›X[›Ü›YYÜ]×ÜÝš[™×ÛÜÜÞJ
Kˆ	›Z\ÜÚ[™×ÛÝ]]×ÜÝš[™×ÛÜÜÞJ
Kˆ›Û™Kˆ[˜[\Ú\ÔXÚÙ]\ØÛÜÝ\™NŽ™Y˜][

Kˆ˜[ÙKˆ
Bˆ™^XÝÙ\œŠ›Z\ÜÚ[™È[™Ú[È™Z™XÝYŠNÂˆ\ÜÙ\J\œ›Ü‹˜ÛÛZ[œÊ›Z\ÜÚ[™ÈÚ\[™Ú[ÈŠJNÂˆ\ÜÙ\JÝŽ™œÎŽœÞ[[[š×ÛY]Y]J	›Z\ÜÚ[™×ÛÝ]]
Kš\×Ù\œŠ
JNÂˆÝŽ™œÎŽœ™[[Ý™WÙ\—Ø[
›ÛÝ
K™^XÝ
œ™[[Ý™H\ÛÛ]YXÚÙ]š^\™H\™XÝÜžHŠNÂˆB‚ˆÖÝ\ÝBˆ›ˆ[˜[\Ú\×ÜXÚÙ]Ü™YXÝ×ÙY˜][ÛÝ]]Ø[™Ù\ØØ\\×ÛÜÚ[—Ý^

HÂˆ]]]Ø\ÙHHÝ\\ŽŽ™[[×ØØ\ÙJ
NÂˆØ\ÙK]HH”ÑPÔ‘UUH‹š[Ê
NÂˆØ\ÙK™[]Y\ÈH™XÈVÂˆ^[Ý]Ù[]J”ÑPÔ‘USOˆ‹XÝÜˆ‹˜[ÙJKˆ^[Ý]Ù[]J”ÑPÔ‘U”U“È‹XÝÜˆ‹˜[ÙJKˆNÂˆØ\ÙK›[šÜË˜ÛX\Š
NÂˆ]HHØ\ÙK™[]Y\ÖÌKšYÂˆ]ˆHØ\ÙK™[]Y\ÖÌWKšYÂˆØ\ÙK›[šÜËœ\Ú
Ý\\ŽŽ“[šÈÂˆœ›ÛNˆKˆÎˆ‹ˆÛÛ›™XÝ[Û—ÚYˆ”ÑPÔ‘URQ‹š[Ê
KˆX™[ˆ“P‘S	ˆÑPÔ‘U‹š[Ê
Kˆ]Nˆˆ‹š[Ê
KˆÛÛ™šY[˜ÙNˆËˆ\™XÝYˆYKˆ›Ý\Îˆ”ÑPÔ‘U“ÕH‹š[Ê
KˆÛÝ\˜ÙWÛ›Ý\Îˆ”ÑPÔ‘UÓÕTÑH“ÕH‹š[Ê
KˆÛÝ\˜ÙWÜ™Y™\™[˜ÙNˆ”ÑPÔ‘U‘Qˆ‹š[Ê
Kˆ[™Ù\ÝÜÛÝ\˜ÙNˆ›Û™Kˆ]šX]\Îˆ™XÈV×KˆJNÂˆ]Y˜][BˆÝ\\ŽŽ˜[˜[\Ú\×ÜXÚÙ]ÜÝ™Ê	˜Ø\ÙKÝ\\ŽŽ[˜[\Ú\ÔXÚÙ]\ØÛÜÝ\™NŽ™Y˜][

JK[Ü˜\

NÂˆ›ÜˆÙXÜ™][ˆÂˆ”ÑPÔ‘UUH‹ˆ”ÑPÔ‘USOˆ‹ˆ”ÑPÔ‘U”U“È‹ˆ”ÑPÔ‘URQ‹ˆ“P‘S	ˆÑPÔ‘U‹ˆ”ÑPÔ‘U‘Qˆ‹ˆ”ÑPÔ‘U“ÕH‹ˆHÂˆ\ÜÙ\JYY˜][˜ÛÛZ[œÊÙXÜ™]
JNÂˆBˆ\ÜÙ\JY˜][˜ÛÛZ[œÊ‘[]HHŠJNÂˆ]ÜYHÝ\\ŽŽ˜[˜[\Ú\×ÜXÚÙ]ÜÝ™Êˆ	˜Ø\ÙKˆÝ\\ŽŽ[˜[\Ú\ÔXÚÙ]\ØÛÜÝ\™HÂˆ˜[Y\ÎˆYKˆ™[][ÛœÚ\ÛX™[ÎˆYKˆYÎˆYKˆ]šY[˜ÙWÜ™Y™\™[˜Ù\ÎˆYKˆKˆ
Bˆ[Ü˜\

NÂˆ\ÜÙ\JÜY˜ÛÛZ[œÊ”ÑPÔ‘U	›ÐSI™ÝÈŠJNÂˆ\ÜÙ\JÜY˜ÛÛZ[œÊ“P‘S	˜[\ÈÑPÔ‘UŠJNÂˆ\ÜÙ\JÜY˜ÛÛZ[œÊ”ÑPÔ‘URQŠJNÂˆ\ÜÙ\JÜY˜ÛÛZ[œÊ”ÑPÔ‘U‘QˆŠJNÂˆ]™\ÜHÝ\\ŽŽ˜[˜[\Ú\×ÜXÚÙ]Ü™\Ü
ˆ	˜Ø\ÙKˆÝ\\ŽŽ[˜[\Ú\ÔXÚÙ]\ØÛÜÝ\™NŽ™Y˜][

Kˆ	˜Ø\ÙK˜XÝ]™WØÚ\Ý]Kˆ
NÂˆ\ÜÙ\J™\Ü˜ÛÛZ[œÊ‘š[™[™ÜÈ
ÛÙØ\™HÙ[™\˜]Y›Èš[™[™ÜÊHŠJNÂˆ\ÜÙ\J™\Ü˜ÛÛZ[œÊÜÛÙÞH[™YÙÜ™YØ]HÛÝ[ÈX^HÝ[Y[YžH[ÜHŠJNÂˆB‚ˆÖÝ\ÝBˆ›ˆ[˜[\Ú\×ÜXÚÙ]Ü™\Ü×Ù]XÝYØÛÛ[][š]Y\×Ø[™ØÜ›ÜÜ×ÙÜ›Ý\Ü™XÛÜ™Ê
HÂˆ]]]Ø\ÙHHÝ\\ŽŽ™[[×ØØ\ÙJ
NÂˆØ\ÙK™[]Y\ÈH
K‹LLŠBˆ›X\
[™^Âˆ]˜[YHHYˆ[™^OHÈÂˆ”’UU_PÕÔˆ
ØÜš\ˆ‹×ÛÝÛ™Y

BˆH[ÙHÂˆ›Ü›X]J”’UUHPÕÔˆÚ[™^HŠBˆNÂˆ]]][]HH^[Ý]Ù[]J	›˜[YKPÕÔˆ‹˜[ÙJNÂˆ[]KšYH]ZYŽ™œ›ÛWÝLLŽ
[™^
NÂˆ[]BˆJBˆ˜ÛÛXÝ

NÂˆ]]][šÜÈH™XÎŽ›™]Ê
NÂˆ›Üˆ
Ý\[™
H[ˆÊWÝLLŽWÝLLŽ
K
WÝLLŽWÝLLŽ
K
WÝLLŽL×ÝLLŽ
WHÂˆ›Üˆœ›ÛH[ˆÝ\‹™[™Âˆ›ÜˆÈ[ˆœ›ÛH
ÈK‹™[™Âˆ[šÜËœ\Ú
Ý\\ŽŽ“[šÈÂˆœ›ÛNˆ]ZYŽ™œ›ÛWÝLLŽ
œ›ÛJKˆÎˆ]ZYŽ™œ›ÛWÝLLŽ
ÊKˆÛÛ›™XÝ[Û—ÚYˆ›Ü›X]J’S•T“S^Ùœ›Û_K^ÝßHŠKˆX™[ˆ’S•T“S‹š[Ê
Kˆ]NˆÝš[™ÎŽ›™]Ê
KˆÛÛ™šY[˜ÙNˆ‹ˆ\™XÝYˆ˜[ÙKˆ›Ý\ÎˆÝš[™ÎŽ›™]Ê
KˆÛÝ\˜ÙWÛ›Ý\ÎˆÝš[™ÎŽ›™]Ê
KˆÛÝ\˜ÙWÜ™Y™\™[˜ÙNˆÝš[™ÎŽ›™]Ê
Kˆ[™Ù\ÝÜÛÝ\˜ÙNˆ›Û™Kˆ]šX]\Îˆ™XÎŽ›™]Ê
KˆJNÂˆBˆBˆBˆ›Üˆ
œ›ÛKË\™XÝY
H[ˆÂˆ
×ÝLLŽ—ÝLLŽYJKˆ
K˜[ÙJKˆ
‹ËYJKˆ
ËLYJKˆHÂˆ[šÜËœ\Ú
Ý\\ŽŽ“[šÈÂˆœ›ÛNˆ]ZYŽ™œ›ÛWÝLLŽ
œ›ÛJKˆÎˆ]ZYŽ™œ›ÛWÝLLŽ
ÊKˆÛÛ›™XÝ[Û—ÚYˆ›Ü›X]JÔ“ÔÔË^Ùœ›Û_K^ÝßHŠKˆX™[ˆÓÓ•PÕÈ‹š[Ê
Kˆ]NˆÝš[™ÎŽ›™]Ê
KˆÛÛ™šY[˜ÙNˆ‹ˆ\™XÝYˆ›Ý\ÎˆÝš[™ÎŽ›™]Ê
KˆÛÝ\˜ÙWÛ›Ý\ÎˆÝš[™ÎŽ›™]Ê
KˆÛÝ\˜ÙWÜ™Y™\™[˜ÙNˆÝš[™ÎŽ›™]Ê
Kˆ[™Ù\ÝÜÛÝ\˜ÙNˆ›Û™Kˆ]šX]\Îˆ™XÎŽ›™]Ê
KˆJNÂˆBˆØ\ÙK›[šÜÈH[šÜÎÂ‚ˆ]Y˜][HÝ\\ŽŽ˜[˜[\Ú\×ÜXÚÙ]Ü™\Ü
ˆ	˜Ø\ÙKˆ[˜[\Ú\ÔXÚÙ]\ØÛÜÝ\™NŽ™Y˜][

Kˆ	˜Ø\ÙK˜XÝ]™WØÚ\Ý]Kˆ
NÂˆ\ÜÙ\JˆY˜][˜ÛÛZ[œÊˆŠŠÛÛ[][š]HJŠˆ0­È[]Y\Îˆ[]HK[]H‹[]HË[]H‚ˆ
Kˆ[™^XÝYÛÛ[][š]HY[X™\œÚ\Ý[[X\žN—žÙY˜][H‚ˆ
NÂˆ\ÜÙ\JY˜][˜ÛÛZ[œÊˆŠŠÛÛ[][š]HŠŠˆ0­È[]Y\Îˆ[]HK[]H‹[]HË[]H‚ˆ
JNÂˆ\ÜÙ\JY˜][˜ÛÛZ[œÊˆŠŠÛÛ[][š]HÊŠˆ0­È[]Y\Îˆ[]HK[]HL[]HLK[]HLˆ‚ˆ
JNÂˆ\ÜÙ\JY˜][˜ÛÛZ[œÊŸÛÛ[][š]HH8¡¥ÛÛ[][š]HˆÈˆHHHŠJNÂˆ\ÜÙ\JˆY˜][˜ÛÛZ[œÊŸ˜[šÈ[]H\™XÝY™]ÙY[›™\ÜÈ[™\™XÝY™]ÙY[›™\ÜÈŠBˆ
NÂˆ\ÜÙ\JY˜][˜ÛÛZ[œÊŸÝ]ÛÚ[™ÈÛÛ[][š]Y\È[˜ÛÛZ[™ÈÛÛ[][š]Y\ÈÝ]ÛÚ[™È™ZYÚ›ÜœÈ[˜ÛÛZ[™È™ZYÚ›ÜœÈŠJNÂˆ\ÜÙ\JY˜][˜ÛÛZ[œÊ™^XÝ[\ÛÝ\˜ÙHœ˜[™\È
L‹ÌLˆ[]HÛÝ\˜Ù\ÊHŠJNÂˆ\ÜÙ\JY˜][˜ÛÛZ[œÊŸH[]HÈŠJNÂˆ\ÜÙ\JY˜][˜ÛÛZ[œÊ™Ü™YYH\™XÝY[Ù[\š]HØØ[[[Ý™H]\š\ÝXÈŠJNÂˆ\ÜÙ\JY˜][˜ÛÛZ[œÊ™\Ý[˜ÝÜ™\™Y[™Ú[Z\ˆÛ™H\˜ÈŠJNÂˆ\ÜÙ\JY˜][˜ÛÛZ[œÊ”™\X]Y™XÛÜ™È™[XZ[ˆXÝ]š]HÛÝ[ÈŠJNÂˆ\ÜÙ\JY˜][˜ÛÛZ[œÊ››Ý\ÜÙ\Y™X[]ÛÜ›Ü›Ý\ÈÜˆY™š[X][ÛœÈŠJNÂˆ\ÜÙ\JYY˜][˜ÛÛZ[œÊ”’UUHPÕÔˆŠJNÂˆ\ÜÙ\JYY˜][˜ÛÛZ[œÊ”’UU_PÕÔˆŠJNÂˆ\ÜÙ\JYY˜][˜ÛÛZ[œÊ	•]ZYŽ™œ›ÛWÝLLŽ
ÊK×ÜÝš[™Ê
JJNÂ‚ˆ]\ØÛÜÙYHÝ\\ŽŽ˜[˜[\Ú\×ÜXÚÙ]Ü™\Ü
ˆ	˜Ø\ÙKˆ[˜[\Ú\ÔXÚÙ]\ØÛÜÝ\™HÂˆ˜[Y\ÎˆYKˆYÎˆYKˆ‹‘Y˜][Ž™Y˜][

BˆKˆ	˜Ø\ÙK˜XÝ]™WØÚ\Ý]Kˆ
NÂˆ\ÜÙ\J\ØÛÜÙY˜ÛÛZ[œÊ”’UUWPÕÔˆ
—ØÜš\ˆ0­ÈPÕÔˆŠJNÂˆ\ÜÙ\JY\ØÛÜÙY˜ÛÛZ[œÊØÜš\ˆŠJNÂˆ\ÜÙ\J\ØÛÜÙY˜ÛÛZ[œÊ	•]ZYŽ™œ›ÛWÝLLŽ
ÊK×ÜÝš[™Ê
JJNÂˆB‚ˆÖÝ\ÝBˆ›ˆ[˜[\Ú\×ÜXÚÙ]Ü›Ý]\×Ü™]™\œÙYØ[™ÚYÚÛ][\XÚ]WÜ™XÛÜ™×Ù\Ý[˜ÝJ
HÂˆ]]]Ø\ÙHHÝ\\ŽŽ™[[×ØØ\ÙJ
NÂˆ]]]š\œÝH^[Ý]Ù[]J‘š\œÝ‹”T”ÓÓˆ‹˜[ÙJNÂˆ]]]ÙXÛÛ™H^[Ý]Ù[]J”ÙXÛÛ™‹“Ô‘ÐS’VUSÓˆ‹˜[ÙJNÂˆš\œÝžHŒÌŽÂˆš\œÝžHHÂˆÙXÛÛ™žHŽÂˆÙXÛÛ™žHHÂˆ]š\œÝÚYHš\œÝšYÂˆ]ÙXÛÛ™ÚYHÙXÛÛ™šYÂˆØ\ÙK™[]Y\ÈH™XÈVÙš\œÝÙXÛÛ™NÂˆØ\ÙK›[šÜÈH
‹ŒLÊBˆ›X\
[™^Âˆ]™]™\œÙYH[™^	HÈOHŽÂˆÝ\\ŽŽ“[šÈÂˆœ›ÛNˆYˆ™]™\œÙYÈÙXÛÛ™ÚYH[ÙHÈš\œÝÚYKˆÎˆYˆ™]™\œÙYÈš\œÝÚYH[ÙHÈÙXÛÛ™ÚYKˆÛÛ›™XÝ[Û—ÚYˆ›Ü›X]J”“ÕUK^Ú[™^ŒŸHŠKˆX™[ˆÓÓ•PÕÈ‹š[Ê
Kˆ]NˆÝš[™ÎŽ›™]Ê
KˆÛÛ™šY[˜ÙNˆ‹ˆ\™XÝYˆ[™^	HÈOHKˆ›Ý\ÎˆÝš[™ÎŽ›™]Ê
KˆÛÝ\˜ÙWÛ›Ý\ÎˆÝš[™ÎŽ›™]Ê
KˆÛÝ\˜ÙWÜ™Y™\™[˜ÙNˆÝš[™ÎŽ›™]Ê
Kˆ[™Ù\ÝÜÛÝ\˜ÙNˆ›Û™Kˆ]šX]\Îˆ™XÎŽ›™]Ê
KˆBˆJBˆ˜ÛÛXÝ

NÂ‚ˆ]Ý™ÈHÝ\\ŽŽ˜[˜[\Ú\×ÜXÚÙ]ÜÝ™Êˆ	˜Ø\ÙKˆÝ\\ŽŽ[˜[\Ú\ÔXÚÙ]\ØÛÜÝ\™HÂˆYÎˆYKˆ‹‘Y˜][Ž™Y˜][

BˆKˆ
Bˆ™^XÝ
œ™[™\ˆ[\˜[[™[][ÛœÚ\™XÛÜ™ÈŠNÂˆ]YÙWÙÜ›Ý\ÈHÝ™Âˆ›[™\Ê
Bˆ™š[\Š[™_[™K˜ÛÛZ[œÊ™]K\™XÛÜ™HŠH	‰ˆ[™K˜ÛÛZ[œÊ[™HOHŠJBˆ˜ÛÛXÝŽ™XÏÏŠ
NÂˆ\ÜÙ\Ù\HJYÙWÙÜ›Ý\Ë›[Š
KLÊNÂˆ›Üˆ[™^[ˆ‹ŒLÈÂˆ\ÜÙ\JÝ™Ë˜ÛÛZ[œÊ	™›Ü›X]J™]K\™XÛÜ™W”“ÕUK^Ú[™^ŒŸWˆŠJJNÂˆB‚ˆ]ÛÛÜ™[˜]HH[™Nˆ	œÝ‹Ù^Nˆ	œÝŸOˆŒÌˆÂˆ]]šX]HH›Ü›X]JžÚÙ^_OWˆŠNÂˆ]Ý\H[™K™š[™
	˜]šX]JK™^XÝ
›[™HÛÛÜ™[˜]H]šX]HŠH
È]šX]K›[Š
NÂˆ][™H[™VÜÝ\‹—K™š[™
	È‰ÊK™^XÝ
›[™HÛÛÜ™[˜]H\›Z[˜]ÜˆŠH
ÈÝ\Âˆ[™VÜÝ\‹™[™Kœ\œÙJ
K™^XÝ
›[Y\šXÈÕ‘ÈÛÛÜ™[˜]HŠBˆNÂˆ]]]Ù[ÛY]šY\ÈHÝŽ˜ÛÛXÝ[ÛœÎŽ’\ÚÙ]Ž›™]Ê
NÂˆ›Üˆ[™H[ˆYÙWÙÜ›Ý\ÈÂˆ]š\œÝH
ÛÛÜ™[˜]J[™KžHŠKÛÛÜ™[˜]J[™KžLHŠJNÂˆ]ÙXÛÛ™H
ÛÛÜ™[˜]J[™KžˆŠKÛÛÜ™[˜]J[™KžLˆŠJNÂˆ]
Ý\[™
HHYˆš\œÝŒÙXÛÛ™Œ
š\œÝŒOHÙXÛÛ™Œ	‰ˆš\œÝŒHHÙXÛÛ™ŒJBˆÂˆ
š\œÝÙXÛÛ™
BˆH[ÙHÂˆ
ÙXÛÛ™š\œÝ
BˆNÂˆÙ[ÛY]šY\Ëš[œÙ\
›Ü›X]JˆžÎ‹ŒŸKÎ‹ŒŸ_Î‹ŒŸKÎ‹ŒŸH‹ˆÝ\ŒÝ\ŒK[™Œ[™ŒBˆ
JNÂˆBˆ\ÜÙ\Ù\HJÙ[ÛY]šY\Ë›[Š
KLË™XXÚ™XÛÜ™]\Ý]™H]ÈÝÛˆ[™HŠNÂˆB‚ˆÖÝ\ÝBˆ›ˆ]ZXÚ×ØÛÛ[X[™ÜÙX\˜ÚÛX]Ú\×ÛX™[×Ø[™ÚÙ^]ÛÜ™×ØØ\ÙWÚ[œÙ[œÚ]]™[J
HÂˆ\ÜÙ\JÝ\\ŽŽœ]ZXÚ×ØÛÛ[X[™ÛX]Ú\ÊˆˆÜ[‹ˆ”ÔS™]šY]È‹ˆ™]X˜\ÙH]Y\žH‚ˆ
JNÂˆ\ÜÙ\JÝ\\ŽŽœ]ZXÚ×ØÛÛ[X[™ÛX]Ú\ÊˆÐTT‘H‹ˆ]]ÛX][Ûˆ‹ˆ”ÔS›ØœÈØÚY[YØ\\™\È‚ˆ
JNÂˆ\ÜÙ\JÝ\\ŽŽœ]ZXÚ×ØÛÛ[X[™ÛX]Ú\ÊˆœÜ[[ÛHÛÛXÝÈ‹ˆ”™]šY]ÈÔS[ˆ0­È[ÛHÛÛXÝÈ‹ˆ˜]]ÛX][ÛˆØÚY[Y\ÝÜžH‚ˆ
JNÂˆ\ÜÙ\J\Ý\\ŽŽœ]ZXÚ×ØÛÛ[X[™ÛX]Ú\ÊˆœÜ[[ÛHZ\ÜÚ[™È‹ˆ”™]šY]ÈÔS[ˆ0­È[ÛHÛÛXÝÈ‹ˆ˜]]ÛX][ÛˆØÚY[Y\ÝÜžH‚ˆ
JNÂˆ\ÜÙ\JÝ\\ŽŽœ]ZXÚ×ØÛÛ[X[™ÛX]Ú\Êˆ™š]‹ˆ‘š]Ú\‹ˆ™š][[]Y\È™\Ù]›ÛÛHœ˜[YHÚ\šY]ÜÜ‚ˆ
JNÂˆ\ÜÙ\JÝ\\ŽŽœ]ZXÚ×ØÛÛ[X[™ÛX]Ú\ÊˆšY]ÜÜ‹ˆ‘š]Ú\‹ˆ™š][[]Y\È™\Ù]›ÛÛHœ˜[YHÚ\šY]ÜÜ‚ˆ
JNÂˆ\ÜÙ\JÝ\\ŽŽœ]ZXÚ×ØÛÛ[X[™ÛX]Ú\Êˆ›Ü[ˆ‹ˆ“Ü[ˆØ\ÙH‹ˆ›ØY^\Ý[™ÈØ\ÙHš[H™XÙ[Ø]™Y‚ˆ
JNÂˆ\ÜÙ\JÝ\\ŽŽœ]ZXÚ×ØÛÛ[X[™ÛX]Ú\Êˆ˜›[šÈ‹ˆ“™]ÈØ\ÙH‹ˆ˜Ü™X]H›[šÈØ\ÙHš[H‚ˆ
JNÂˆ\ÜÙ\JÝ\\ŽŽœ]ZXÚ×ØÛÛ[X[™ÛX]Ú\Êˆ‹Ú\‹˜Ø[˜\ÈŠJNÂˆ\ÜÙ\J\Ý\\ŽŽœ]ZXÚ×ØÛÛ[X[™ÛX]Ú\Êˆ››Û™^\Ý[‹ˆ]]ÛX][Ûˆ‹ˆœÜ[›ØœÈØÚY[YØ\\™\È‚ˆ
JNÂˆB‚ˆÖÝ\ÝBˆ›ˆ^\›˜[ØØ\ÙWÝ\]WÚ\×Ù]XÝYØ[™ÛÙ™™\™YÝÚ]Ý]Ü™\XÚ[™×ÛY[[ÜžJ
HÂˆ]›ÛÝHÝŽ™[ŽŽ[\Ù\Š
Kš›Ú[Š›Ü›X]Jˆ˜\˜Ú[›ÝX›ÛÚËY^\›˜[XØ\ÙK]\]K^ßH‹ˆ]ZYŽ›™]×Ý

Bˆ
JNÂˆÝŽ™œÎŽ˜Ü™X]WÙ\—Ø[
	œ›ÛÝ
K™^XÝ
˜Ü™X]HØ\ÙH\]Hš^\™H\™XÝÜžHŠNÂˆ]Ø\ÙWÜ]H›ÛÝš›Ú[ŠœØÚY[Y˜Ø\ÙKšœÛÛˆŠNÂˆ]Ø\ÙNˆØ\ÙQš[HBˆÙ\™WÚœÛÛŽŽ™œ›ÛWÜÝŠ[˜ÛYWÜÝˆJ‹‹‹Ùš^\™\ËØÚ\ØÛÜœ™XÝ™\ÜË˜Ø\ÙKšœÛÛˆŠJBˆ™^XÝ
˜ÛÜœ™XÝ™\ÜÈš^\™H\œÙ\ÈŠNÂˆ]ÜšYÚ[˜[Ý]HHØ\ÙK]K˜ÛÛ™J
NÂˆ]˜\Ù[[™HHÙ\™WÚœÛÛŽŽ×ÜÝš[™Ê	˜Ø\ÙJK™^XÝ
œÙ\šX[^™H˜\Ù[[™HØ\ÙHŠNÂˆÝŽ™œÎŽÜš]J	˜Ø\ÙWÜ]	˜˜\Ù[[™JK™^XÝ
Üš]H˜\Ù[[™HØ\ÙHŠNÂˆ]]]\H\Ž˜]]ÛX][Û—ØÛÛ^
Ø\ÙK	˜Ø\ÙWÜ]×ÜÝš[™×ÛÜÜÞJ
JNÂˆ\™\Ú×ØØ\ÙWÚœÛÛˆHÛÛYJ˜\Ù[[™K˜ÛÛ™J
JNÂ‚ˆ]]]^\›˜[WÝ\]YˆØ\ÙQš[HBˆÙ\™WÚœÛÛŽŽ™œ›ÛWÜÝŠ[˜ÛYWÜÝˆJ‹‹‹Ùš^\™\ËØÚ\ØÛÜœ™XÝ™\ÜË˜Ø\ÙKšœÛÛˆŠJBˆ™^XÝ
\]YÛÜœ™XÝ™\ÜÈš^\™H\œÙ\ÈŠNÂˆ][—ÚYH]ZYŽ›™]×Ý

NÂˆ^\›˜[WÝ\]Y˜]]ÛX][Û—Ü[œËœ\Ú
ˆÙ\™WÚœÛÛŽŽ™œ›ÛWÝ˜[YJÙ\™WÚœÛÛŽŽšœÛÛˆJÂˆšYŽˆ[—ÚYˆš›Ø—ÚYŽˆ]ZYŽ›™]×Ý

Kˆš›Ø—Û˜[YHŽˆ›šYÚHÛ[Ûˆ™]šY]È‹ˆœÝ\YØ]ŽˆŒŒ‹LLKLŽŒŒˆ‹ˆ™š[š\ÚYØ]ŽˆŒŒ‹LLKLŽŒŒVˆ‹ˆœÝXØÙ\ÜÈŽˆYKˆ›Y\ÜØYÙHŽˆ˜Ø\\™Y‹ˆšYÙÙ\ˆŽˆœØÚY[Y‚ˆJJBˆ™^XÝ
œØÚY[Y[ˆš^\™H\œÙ\ÈŠKˆ
NÂˆ]\]YHÙ\™WÚœÛÛŽŽ×ÜÝš[™Ê	™^\›˜[WÝ\]Y
K™^XÝ
œÙ\šX[^™H\]YØ\ÙHŠNÂˆÝŽ™œÎŽÜš]J	˜Ø\ÙWÜ]\]Y
K™^XÝ
œ™\XÙHØ\ÙHÚ]^\›˜[\]HŠNÂˆ\˜Ø\ÙWÙ\Ú×ØÚXÚ×Ø]HÝŽ[YNŽ’[œÝ[Ž››ÝÊ
HHÝŽ[YNŽ‘\˜][ÛŽŽ™œ›ÛWÜÙXÜÊŠNÂ‚ˆ\œÛÙ^\›˜[ØØ\ÙWÝ\]J
NÂ‚ˆ\ÜÙ\J\™^\›˜[ØØ\ÙWÝ\]JNÂˆ\ÜÙ\Ù\HJ\™^\›˜[ÜØÚY[YÜ[—ÚYÛÛYJ[—ÚY
JNÂˆ\ÜÙ\Ù\HJ\˜Ø\ÙK]KÜšYÚ[˜[Ý]JNÂˆ\ÜÙ\Ù\HJ\™\Ú×ØØ\ÙWÚœÛÛ‹˜\×Ù\™YŠ
KÛÛYJ˜\Ù[[™K˜\×ÜÝŠ
JJNÂ‚ˆ]ÛÛ^HYÝZNŽÛÛ^Ž™Y˜][

NÂˆ]]]œ˜[YHHYœ˜[YNŽ‘œ˜[YNŽ—Û™]×ÚÚ]\Ý

NÂˆ]Ú\\ÈH™[™\—ÚXY\Ü×Ø\Ùœ˜[YJ	˜ÛÛ^	›]]\	›]]œ˜[YKŒ™XÎŽ›™]Ê
JNÂˆ\ÜÙ\J\™^\›˜[ØØ\ÙWÝ\]JNÂˆ\ÜÙ\Jš[™ÚXY\Ü×Ý^ÜÚ[
	œÚ\\Ë‘š[HŠKš\×ÜÛÛYJ
JNÂ‚ˆ\œ™\]Y\ÝÙ^\›˜[ØØ\ÙWÜ™[ØY

NÂˆØZ]Ù›Ü—ØØ\ÙWÛØY
	›]]\	˜ÛÛ^
NÂˆ\ÜÙ\J\œYÙHOHÝ\\ŽŽ•ÛÜšÜÜXÙTYÙNŽ‘]JNÂˆ\ÜÙ\J\™]WÛ[ÙHOHÝ\\ŽŽ‘]S[ÙNŽ]]ÛX][ÛŠNÂˆ\ÜÙ\Ù\HJ\˜]]ÛX][Û—Ü[—Ùš[\‹[—ÚY×ÜÝš[™Ê
JNÂˆ\ÜÙ\Ù\HJ\˜]]ÛX][Û—Ü[—ÝšYÙÙ\—Ùš[\‹˜[ŠNÂˆ\ÜÙ\Jˆ\œÝ]\Ë˜ÛÛZ[œÊ”ÐÒQSQÔS•SˆÐQQŠKˆ[™^XÝYØYÝ]\ÎˆßH‹ˆ\œÝ]\Âˆ
NÂ‚ˆ]Ú\\ÈH™[™\—ÚXY\Ü×Ø\Ùœ˜[YJ	˜ÛÛ^	›]]\	›]]œ˜[YKŒ™XÎŽ›™]Ê
JNÂˆ\ÜÙ\Jš[™ÚXY\Ü×Ý^ÜÚ[
	œÚ\\Ë‘š[HŠKš\×ÜÛÛYJ
JNÂˆ›Ü
\
NÂˆÝŽ™œÎŽœ™[[Ý™WÙ\—Ø[
›ÛÝ
K™^XÝ
œ™[[Ý™HØ\ÙH\]Hš^\™H\™XÝÜžHŠNÂˆB‚ˆÖÝ\ÝBˆ›ˆ]ZXÚ×ØØ\ÙWØXÝ[Ûœ×ÚÙY\ÝWÝ[œØ]™YØÚ[™ÙWØÛÛ™š\›X][ÛŠ
HÂˆ]Ø\ÙNˆØ\ÙQš[HBˆÙ\™WÚœÛÛŽŽ™œ›ÛWÜÝŠ[˜ÛYWÜÝˆJ‹‹‹Ùš^\™\ËØÚ\ØÛÜœ™XÝ™\ÜË˜Ø\ÙKšœÛÛˆŠJBˆ™^XÝ
˜ÛÜœ™XÝ™\ÜÈš^\™H\ÈH˜[YØ\ÙHŠNÂˆ]]]\H\Ž˜]]ÛX][Û—ØÛÛ^
Ø\ÙK‹Ý\Ü]ZXÚËXØ\ÙKXXÝ[ÛœË˜Ø\ÙKšœÛÛˆŠNÂˆ\˜Ø\ÙK™\ØÜš\[ÛˆH•[œØ]™YY]‹š[Ê
NÂ‚ˆ\œ™\]Y\ÝØØ\ÙWØXÝ[ÛŠÝ\\ŽŽ”[™[™ÐØ\ÙPXÝ[ÛŽŽ“Ü[ŠNÂˆ\ÜÙ\JX]Ú\ÈJˆ\œ[™[™×ØØ\ÙWØXÝ[Û‹ˆÛÛYJÝ\\ŽŽ”[™[™ÐØ\ÙPXÝ[ÛŽŽ“Ü[ŠBˆ
JNÂˆ\œ™\]Y\ÝØØ\ÙWØXÝ[ÛŠÝ\\ŽŽ”[™[™ÐØ\ÙPXÝ[ÛŽŽ“™]ÊNÂˆ\ÜÙ\JX]Ú\ÈJˆ\œ[™[™×ØØ\ÙWØXÝ[Û‹ˆÛÛYJÝ\\ŽŽ”[™[™ÐØ\ÙPXÝ[ÛŽŽ“™]ÊBˆ
JNÂˆB‚ˆÖÝ\ÝBˆ›ˆ]ZXÚ×ÛÜ[—ØØ\ÙWØÛÛ[X[™×Ü™XXÚÝ[œØ]™YØÚ[™ÙWØÛÛ™š\›X][ÛŠ
HÂˆ]Ø\ÙNˆØ\ÙQš[HBˆÙ\™WÚœÛÛŽŽ™œ›ÛWÜÝŠ[˜ÛYWÜÝˆJ‹‹‹Ùš^\™\ËØÚ\ØÛÜœ™XÝ™\ÜË˜Ø\ÙKšœÛÛˆŠJBˆ™^XÝ
˜ÛÜœ™XÝ™\ÜÈš^\™H\ÈH˜[YØ\ÙHŠNÂˆ]]]\H\Ž˜]]ÛX][Û—ØÛÛ^
Ø\ÙK‹Ý\Ü]ZXÚË[Ü[‹XØ\ÙKXXÝ[ÛœË˜Ø\ÙKšœÛÛˆŠNÂˆ\˜Ø\ÙK™\ØÜš\[ÛˆH•[œØ]™YY]‹š[Ê
NÂˆ\˜Ø\ÙWÜ]Ú[œ]HÛÛ˜Ø]Jˆ[ˆJÐT‘Ó×ÓPS’Q‘TÕÑTˆŠKˆ‹Ùš^\™\ËØÚ\ØÛÜœ™XÝ™\ÜË˜Ø\ÙKšœÛÛˆ‚ˆ
Bˆš[Ê
NÂˆ\˜ÛÛ[X[™Ü[]WÛÜ[ˆHYNÂ‚ˆ]ÛÛ^HYÝZNŽÛÛ^Ž™Y˜][

NÂˆ]]]œ˜[YHHYœ˜[YNŽ‘œ˜[YNŽ—Û™]×ÚÚ]\Ý

NÂˆ]]][YHHŒÂˆ]Ü[—Ü[]HBˆ™[™\—ÚXY\Ü×Ø\Ùœ˜[YJ	˜ÛÛ^	›]]\	›]]œ˜[YK[YK™XÎŽ›™]Ê
JNÂˆ\ÜÙ\Jˆš[™ÚXY\Ü×Ý^ÜÚ[
	›Ü[—Ü[]K“Ü[ˆØ\ÙHŠKš\×ÜÛÛYJ
Kˆœ]ZXÚÈÜ[ˆš\ÚX›H^ˆÎßH‹ˆÛÛXÝÚXY\Ü×Ý^Ê	›Ü[—Ü[]JBˆ
NÂˆ\ÜÙ\Jš[™ÚXY\Ü×Ý^ÜÚ[
	›Ü[—Ü[]K“™]ÈØ\ÙHŠKš\×ÜÛÛYJ
JNÂˆ]ÛÜ[—Ü™\]Y\ÝYHÛXÚ×ÚXY\Ü×Ýš\ÚX›WÝ^
ˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆ	›]][YKˆ	›Ü[—Ü[]Kˆ“Ü[ˆØ\ÙH‹ˆ
NÂˆ\ÜÙ\J\œÚÝ×ØØ\ÙWÛÜ[—ÙX[ÙÊNÂˆØZ]Ù›Ü—ØØ\ÙWÛÜ[—Ù\™XÝÜžJ	›]]\	˜ÛÛ^
NÂˆ[YH
ÏHKŒÈŒŒÂˆ]XÚÙ\ˆH™[™\—ÚXY\Ü×Ø\Ùœ˜[YJ	˜ÛÛ^	›]]\	›]]œ˜[YK[YK™XÎŽ›™]Ê
JNÂˆ]Ù[XÝYÙš[HHÛXÚ×ÚXY\Ü×Ýš\ÚX›WÝ^
ˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆ	›]][YKˆ	œXÚÙ\‹ˆ˜ÛÜœ™XÝ™\ÜË˜Ø\ÙKšœÛÛˆ‹ˆ
NÂˆ]ÜXÚÙ\—ÛÜ[™YHÛXÚ×ÚXY\Ü×Ýš\ÚX›WÝ^
ˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆ	›]][YKˆ	œÙ[XÝYÙš[Kˆ“Ü[ˆÙ[XÝYØ\ÙH‹ˆ
NÂˆ\ÜÙ\JX]Ú\ÈJˆ\œ[™[™×ØØ\ÙWØXÝ[Û‹ˆÛÛYJÝ\\ŽŽ”[™[™ÐØ\ÙPXÝ[ÛŽŽ“Ü[ŠBˆ
JNÂ‚ˆ\œ[™[™×ØØ\ÙWØXÝ[ÛˆH›Û™NÂˆ\˜ÛÛ[X[™Ü[]WÛÜ[ˆHYNÂˆ[YH
ÏHKŒÈŒŒÂˆ]™]×Ü[]HBˆ™[™\—ÚXY\Ü×Ø\Ùœ˜[YJ	˜ÛÛ^	›]]\	›]]œ˜[YK[YK™XÎŽ›™]Ê
JNÂˆ]ØY\—Û™]ÈHÛXÚ×ÚXY\Ü×Ýš\ÚX›WÝ^
ˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆ	›]][YKˆ	›™]×Ü[]Kˆ“™]ÈØ\ÙH‹ˆ
NÂˆ\ÜÙ\JX]Ú\ÈJˆ\œ[™[™×ØØ\ÙWØXÝ[Û‹ˆÛÛYJÝ\\ŽŽ”[™[™ÐØ\ÙPXÝ[ÛŽŽ“™]ÊBˆ
JNÂˆB‚ˆÖÝ\ÝBˆ›ˆš[WÛY[WÚ\×Ýš\ÚX›WØ[™ÛÜ[—ØØ\ÙWÜ™\Ù\™\×Ý[œØ]™YØÚ[™Ù\Ê
HÂˆ]Ø\ÙNˆØ\ÙQš[HBˆÙ\™WÚœÛÛŽŽ™œ›ÛWÜÝŠ[˜ÛYWÜÝˆJ‹‹‹Ùš^\™\ËØÚ\ØÛÜœ™XÝ™\ÜË˜Ø\ÙKšœÛÛˆŠJBˆ™^XÝ
˜ÛÜœ™XÝ™\ÜÈš^\™H\ÈH˜[YØ\ÙHŠNÂˆ]]]\H\Ž˜]]ÛX][Û—ØÛÛ^
Ø\ÙK‹Ý\Ùš[K[Y[K[Ü[‹XØ\ÙK˜Ø\ÙKšœÛÛˆŠNÂˆ\˜Ø\ÙK™\ØÜš\[ÛˆH•[œØ]™YY]‹š[Ê
NÂˆ\˜Ø\ÙWÜ]Ú[œ]HÛÛ˜Ø]Jˆ[ˆJÐT‘Ó×ÓPS’Q‘TÕÑTˆŠKˆ‹Ùš^\™\ËØÚ\ØÛÜœ™XÝ™\ÜË˜Ø\ÙKšœÛÛˆ‚ˆ
Bˆš[Ê
NÂ‚ˆ]ÛÛ^HYÝZNŽÛÛ^Ž™Y˜][

NÂˆ]]]œ˜[YHHYœ˜[YNŽ‘œ˜[YNŽ—Û™]×ÚÚ]\Ý

NÂˆ]]][YHHŒÂˆ]ÛÛ˜\ˆH™[™\—ÚXY\Ü×Ø\Ùœ˜[YJ	˜ÛÛ^	›]]\	›]]œ˜[YK[YK™XÎŽ›™]Ê
JNÂˆ\ÜÙ\Jš[™ÚXY\Ü×Ý^ÜÚ[
	ÛÛ˜\‹‘š[HŠKš\×ÜÛÛYJ
JNÂˆ\ÜÙ\Jš[™ÚXY\Ü×Ý^ÜÚ[
	ÛÛ˜\‹“Ü[ˆØ\ÙHŠKš\×ÜÛÛYJ
JNÂˆ]ØÛXÚÙYHÛXÚ×ÚXY\Ü×Ýš\ÚX›WÝ^
ˆ	˜ÛÛ^	›]]\	›]]œ˜[YK	›]][YK	ÛÛ˜\‹‘š[H‹ˆ
NÂˆ[YH
ÏHKŒÈŒŒÂˆ]Y[HH™[™\—ÚXY\Ü×Ø\Ùœ˜[YJ	˜ÛÛ^	›]]\	›]]œ˜[YK[YK™XÎŽ›™]Ê
JNÂˆ\ÜÙ\Jˆš[™ÚXY\Ü×Ý^ÜÚ[
	›Y[K“Ü[ˆØ\Ùx )ˆŠKš\×ÜÛÛYJ
Kˆ‘š[HY[Hš\ÚX›H^ˆÎßH‹ˆÛÛXÝÚXY\Ü×Ý^Ê	›Y[JBˆ
NÂˆ]ÜXÚÙ\—ÛÜ[™YHÛXÚ×ÚXY\Ü×Ýš\ÚX›WÝ^
ˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆ	›]][YKˆ	›Y[Kˆ“Ü[ˆØ\Ùx )ˆ‹ˆ
NÂˆØZ]Ù›Ü—ØØ\ÙWÛÜ[—Ù\™XÝÜžJ	›]]\	˜ÛÛ^
NÂˆ[YH
ÏHKŒÈŒŒÂˆ]XÚÙ\ˆH™[™\—ÚXY\Ü×Ø\Ùœ˜[YJ	˜ÛÛ^	›]]\	›]]œ˜[YK[YK™XÎŽ›™]Ê
JNÂˆ\ÜÙ\Jˆš[™ÚXY\Ü×Ý^ÜÚ[
	œXÚÙ\‹ÚÛÜÙHH”ÓÓˆØ\ÙHš[HŠKš\×ÜÛÛYJ
Kˆ‘š[H8¡¤ˆÜ[ˆØ\ÙH]\ÝÚÝÈHØ\ÙHXÚÙ\ŽˆÎßH‹ˆÛÛXÝÚXY\Ü×Ý^Ê	œXÚÙ\ŠBˆ
NÂˆ]Ù[XÝYÙš[HHÛXÚ×ÚXY\Ü×Ýš\ÚX›WÝ^
ˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆ	›]][YKˆ	œXÚÙ\‹ˆ˜ÛÜœ™XÝ™\ÜË˜Ø\ÙKšœÛÛˆ‹ˆ
NÂˆ]ÛÜ[™YHÛXÚ×ÚXY\Ü×Ýš\ÚX›WÝ^
ˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆ	›]][YKˆ	œÙ[XÝYÙš[Kˆ“Ü[ˆÙ[XÝYØ\ÙH‹ˆ
NÂˆ\ÜÙ\JX]Ú\ÈJˆ\œ[™[™×ØØ\ÙWØXÝ[Û‹ˆÛÛYJÝ\\ŽŽ”[™[™ÐØ\ÙPXÝ[ÛŽŽ“Ü[ŠBˆ
JNÂˆ[YH
ÏHKŒÈŒŒÂˆ]ÛÛ™š\›X][ÛˆBˆ™[™\—ÚXY\Ü×Ø\Ùœ˜[YJ	˜ÛÛ^	›]]\	›]]œ˜[YK[YK™XÎŽ›™]Ê
JNÂˆ\ÜÙ\Jˆš[™ÚXY\Ü×Ý^ÜÚ[
ˆ	˜ÛÛ™š\›X][Û‹ˆ•\ÈØ\ÙH\È[œØ]™YÚ[™Ù\Ëˆ\ØØ\™[H[™ÛÛ[YOÈ‚ˆ
Bˆš\×ÜÛÛYJ
Kˆ‘š[H8¡¤ˆÜ[ˆØ\ÙH]\Ý^ÜÙHH[œØ]™YXÚ[™ÙHÛÛ™š\›X][Ûˆ‚ˆ
NÂˆB‚ˆÖÝ\ÝBˆ›ˆØ\ÙWÛØY[™×Ü›ÙÜ™\Ü×ÛÝ™\›^WØ›ØÚÜ×Ú[œ]Ø[™ÜÚÝÜ×Ùš[WÛ˜[YJ
HÂˆ]Ø\ÙNˆØ\ÙQš[HBˆÙ\™WÚœÛÛŽŽ™œ›ÛWÜÝŠ[˜ÛYWÜÝˆJ‹‹‹Ùš^\™\ËØÚ\ØÛÜœ™XÝ™\ÜË˜Ø\ÙKšœÛÛˆŠJBˆ™^XÝ
˜ÛÜœ™XÝ™\ÜÈš^\™H\ÈH˜[YØ\ÙHŠNÂˆ]]]\H\Ž˜]]ÛX][Û—ØÛÛ^
Ø\ÙK‹Ý\ÛØY[™Ë[Ý™\›^K\Ý\˜Ø\ÙKšœÛÛˆŠNÂˆ\˜Ø\ÙWÜ]Ú[œ]H‹Ý\Û\™ÙKZ[™\ÝYØ][Û‹˜Ø\ÙKšœÛÛˆ‹š[Ê
NÂˆ]
Ù[™\‹™XÙZ]™\ŠHH\ØÎŽ˜Ú[›™[

NÂˆ]ÜÙ[™\ˆHÙ[™\ŽÂˆ\˜Ø\ÙWÛØYÝÛÜšÙ\ˆHÛÛYJ™XÙZ]™\ŠNÂˆ\˜Ø\ÙWÛØYÜ›ÙÜ™\ÜÈHÛÛYJÝŽœÞ[˜ÎŽ\˜ÎŽ›™]ÊÝŽœÞ[˜ÎŽ˜]ÛZXÎŽ]ÛZXÕ\Ú^™NŽ›™]ÊJJJNÂ‚ˆ]ÛÛ^HYÝZNŽÛÛ^Ž™Y˜][

NÂˆ]]]œ˜[YHHYœ˜[YNŽ‘œ˜[YNŽ—Û™]×ÚÚ]\Ý

NÂˆ]]][YHHŒÂˆ]Ú\\ÈH™[™\—ÚXY\Ü×Ø\Ùœ˜[YJ	˜ÛÛ^	›]]\	›]]œ˜[YK[YK™XÎŽ›™]Ê
JNÂˆ]š\ÚX›HHÛÛXÝÚXY\Ü×Ý^Ê	œÚ\\ÊNÂˆ\ÜÙ\J]š\ÚX›Kš]\Š
K˜[žJ^^OH‘š[HŠJNÂˆ\ÜÙ\Jˆš[™ÚXY\Ü×Ý^ÜÚ[
	œÚ\\ËØ[˜Ù[Ü[š[™ÈØ\ÙHŠKš\×ÜÛÛYJ
Kˆ›ØY[™ÈÝ™\›^H]\Ý^ÜÙHHØ^HÈÝÜH[™[™ÈÜ[ˆ‚ˆ
NÂˆ\ÜÙ\Jˆš\ÚX›Kš]\Š
K˜[žJ^^˜ÛÛZ[œÊ“Ü[š[™ÈØ\ÙHŠJKˆ›ØY[™ÈÝ™\›^NˆÝš\ÚX›NßH‚ˆ
NÂˆ\ÜÙ\Jˆš\ÚX›Bˆš]\Š
Bˆ˜[žJ^^˜ÛÛZ[œÊ›\™ÙKZ[™\ÝYØ][Û‹˜Ø\ÙKšœÛÛˆŠJKˆ›ØY[™Èš[[˜[YNˆÝš\ÚX›NßH‚ˆ
NÂˆ\ÜÙ\Jˆš\ÚX›Bˆš]\Š
Bˆ˜[žJ^^˜ÛÛZ[œÊ”\œÚ[™ÈØ\ÙH]HŠJKˆ›ØY[™È\ÙNˆÝš\ÚX›NßH‚ˆ
NÂˆ]ØØ[˜Ù[YHÛXÚ×ÚXY\Ü×Ýš\ÚX›WÝ^
ˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆ	›]][YKˆ	œÚ\\ËˆØ[˜Ù[Ü[š[™ÈØ\ÙH‹ˆ
NÂˆ[YH
ÏHKŒÈŒŒÂˆ]™\Ý[YYH™[™\—ÚXY\Ü×Ø\Ùœ˜[YJ	˜ÛÛ^	›]]\	›]]œ˜[YK[YK™XÎŽ›™]Ê
JNÂˆ\ÜÙ\Jš[™ÚXY\Ü×Ý^ÜÚ[
	œ™\Ý[YY‘š[HŠKš\×ÜÛÛYJ
JNÂˆ\ÜÙ\Ù\HJ\˜Ø\ÙWÜ]Ú[œ]‹Ý\ÛØY[™Ë[Ý™\›^K\Ý\˜Ø\ÙKšœÛÛˆŠNÂˆ\ÜÙ\Ù\HJ\œÝ]\ËÐTÑHÔSˆÐSÑSQ0­ÈÕT”‘S•ÐTÑHÑTŠNÂˆB‚ˆÖÝ\ÝBˆ›ˆØ[˜Ù[ØØ\ÙWÛØYÚÙY\×ØXÝ]™WØØ\ÙWØ[™Ü™\ÝÜ™\×ØXÝ]™WÜ]

HÂˆ]Ø\ÙNˆØ\ÙQš[HBˆÙ\™WÚœÛÛŽŽ™œ›ÛWÜÝŠ[˜ÛYWÜÝˆJ‹‹‹Ùš^\™\ËØÚ\ØÛÜœ™XÝ™\ÜË˜Ø\ÙKšœÛÛˆŠJBˆ™^XÝ
˜ÛÜœ™XÝ™\ÜÈš^\™H\ÈH˜[YØ\ÙHŠNÂˆ]]]\H\Ž˜]]ÛX][Û—ØÛÛ^
Ø\ÙK‹Ý\ØXÝ]™K˜Ø\ÙKšœÛÛˆŠNÂˆ\˜Ø\ÙWÜ]Ú[œ]H‹Ý\ÛÝ\‹˜Ø\ÙKšœÛÛˆ‹š[Ê
NÂˆ]
Ù[™\‹™XÙZ]™\ŠHH\ØÎŽ˜Ú[›™[

NÂˆ]ÜÙ[™\ˆHÙ[™\ŽÂˆ\˜Ø\ÙWÛØYÝÛÜšÙ\ˆHÛÛYJ™XÙZ]™\ŠNÂˆ\˜Ø\ÙWÛØYÜ›ÙÜ™\ÜÈHÛÛYJÝŽœÞ[˜ÎŽ\˜ÎŽ›™]ÊÝŽœÞ[˜ÎŽ˜]ÛZXÎŽ]ÛZXÕ\Ú^™NŽ›™]ÊJJJNÂˆ]XÝ]™WÝ]HH\˜Ø\ÙK]K˜ÛÛ™J
NÂˆ\˜Ø[˜Ù[ØØ\ÙWÛØY

NÂˆ\ÜÙ\J\˜Ø\ÙWÛØYÝÛÜšÙ\‹š\×Û›Û™J
JNÂˆ\ÜÙ\J\˜Ø\ÙWÛØYÜ›ÙÜ™\ÜËš\×Û›Û™J
JNÂˆ\ÜÙ\Ù\HJ\˜Ø\ÙWÜ]Ú[œ]‹Ý\ØXÝ]™K˜Ø\ÙKšœÛÛˆŠNÂˆ\ÜÙ\Ù\HJ\˜Ø\ÙK]KXÝ]™WÝ]JNÂˆ\ÜÙ\Ù\HJ\œÝ]\ËÐTÑHÔSˆÐSÑSQ0­ÈÕT”‘S•ÐTÑHÑTŠNÂˆB‚ˆÖÝ\ÝBˆ›ˆ\™ÙWØØ\ÙWÛÜ[—ØÛÛ™š\›X][Û—Ø]›ÚY×Ù\WÜÛ˜\ÚÝÜÙ\šX[^˜][ÛŠ
HÂˆ]]]Ø\ÙNˆØ\ÙQš[HBˆÙ\™WÚœÛÛŽŽ™œ›ÛWÜÝŠ[˜ÛYWÜÝˆJ‹‹‹Ùš^\™\ËØÚ\ØÛÜœ™XÝ™\ÜË˜Ø\ÙKšœÛÛˆŠJBˆ™^XÝ
˜ÛÜœ™XÝ™\ÜÈš^\™H\ÈH˜[YØ\ÙHŠNÂˆ][\]HHØ\ÙK™[]Y\ÖÌK˜ÛÛ™J
NÂˆØ\ÙK™[]Y\ÈH
‹ŒLÌ
Bˆ›X\
[™^[]HÂˆYˆ]ZYŽ™œ›ÛWÝLLŽ
LÌÌ
È[™^\ÈLLŽ
Kˆ˜[YNˆ›Ü›X]J“\™ÙHÜ[ˆ[]HÚ[™^Œ_HŠKˆ‹[\]K˜ÛÛ™J
BˆJBˆ˜ÛÛXÝ

NÂˆ]]]\H\Ž˜]]ÛX][Û—ØÛÛ^
Ø\ÙK‹Ý\Û\™ÙK[Ü[‹\Ý\˜Ø\ÙKšœÛÛˆŠNÂˆ\˜Ø\ÙK™\ØÜš\[ÛˆH•[œØ]™Y[˜[\ÝÚ[™ÙH‹š[Ê
NÂˆ\˜Ø\ÙWÜ]Ú[œ]H‹Ý\Û™^Z[™\ÝYØ][Û‹˜Ø\ÙKšœÛÛˆ‹š[Ê
NÂ‚ˆ\œ™\]Y\ÝØØ\ÙWØXÝ[ÛŠÝ\\ŽŽ”[™[™ÐØ\ÙPXÝ[ÛŽŽ“Ü[ŠNÂˆ\ÜÙ\J\œ[™[™×ØØ\ÙWØXÝ[Û—ÜØØ[WØÛÛ™š\›X][ÛŠNÂˆ\ÜÙ\JX]Ú\ÈJˆ\œ[™[™×ØØ\ÙWØXÝ[Û‹ˆÛÛYJÝ\\ŽŽ”[™[™ÐØ\ÙPXÝ[ÛŽŽ“Ü[ŠBˆ
JNÂ‚ˆ]ÛÛ^HYÝZNŽÛÛ^Ž™Y˜][

NÂˆ]]]œ˜[YHHYœ˜[YNŽ‘œ˜[YNŽ—Û™]×ÚÚ]\Ý

NÂˆ]]][YHHŒÂˆ]Ùš\œÝÜ›Û\Ùœ˜[YHBˆ™[™\—ÚXY\Ü×Ø\Ùœ˜[YJ	˜ÛÛ^	›]]\	›]]œ˜[YK[YK™XÎŽ›™]Ê
JNÂˆ[YH
ÏHKŒÈŒŒÂˆ]›Û\H™[™\—ÚXY\Ü×Ø\Ùœ˜[YJ	˜ÛÛ^	›]]\	›]]œ˜[YK[YK™XÎŽ›™]Ê
JNÂˆ\ÜÙ\Jˆš[™ÚXY\Ü×Ý^ÜÚ[
ˆ	œ›Û\ˆ“Ü[š[™ÈÜˆÜ™X][™ÈHØ\ÙH™\XÙ\ÈHÝ\œ™[Ø\ÙKˆ‚ˆ
Bˆš\×ÜÛÛYJ
Kˆ›\™ÙKXØ\ÙHÛÛ™š\›X][ÛŽˆÎßH‹ˆÛÛXÝÚXY\Ü×Ý^Ê	œ›Û\
Bˆ
NÂˆ\ÜÙ\Jš[™ÚXY\Ü×Ý^ÜÚ[
	œ›Û\ÛÛ[YHÈÜ[ˆŠKš\×ÜÛÛYJ
JNÂˆ\ÜÙ\Jš[™ÚXY\Ü×Ý^ÜÚ[
	œ›Û\‘\ØØ\™[™Ü[ˆŠKš\×Û›Û™J
JNÂˆ]ØØ[˜Ù[YHÛXÚ×ÚXY\Ü×Ýš\ÚX›WÝ^
ˆ	˜ÛÛ^	›]]\	›]]œ˜[YK	›]][YK	œ›Û\Ø[˜Ù[‹ˆ
NÂˆ\ÜÙ\J\œ[™[™×ØØ\ÙWØXÝ[Û‹š\×Û›Û™J
JNÂˆ\ÜÙ\JX\œ[™[™×ØØ\ÙWØXÝ[Û—ÜØØ[WØÛÛ™š\›X][ÛŠNÂˆ\ÜÙ\Ù\HJ\˜Ø\ÙK™[]Y\Ë›[Š
KLÌ
NÂˆ\ÜÙ\Ù\HJ\˜Ø\ÙWÜ]‹Ý\Û\™ÙK[Ü[‹\Ý\˜Ø\ÙKšœÛÛˆŠNÂˆB‚ˆÖÝ\ÝBˆÖÚYÛ›Ü™HH›ÜZ[ˆ™X\‹]™\ÚÛØ\ÙKXXÝ[Ûˆ][˜ÞHÚXÚÈ›ÜˆLÈ[]Y\ÈÈLÈ[šÜÈ—Bˆ›ˆ™X\—Ý™\ÚÛØØ\ÙWØXÝ[Û—ØÛÛ™š\›\×ÝÚ]Ý]ÜÙ\šX[^š[™×Ù\WÜÛ˜\ÚÝ

HÂˆÛÛœÝS•UWÐÓÕS•ˆ\Ú^™HHWÎNNNÂˆÛÛœÝS’×ÐÓÕS•ˆ\Ú^™HHNWÎNNNÂˆ]]]Ø\ÙNˆØ\ÙQš[HBˆÙ\™WÚœÛÛŽŽ™œ›ÛWÜÝŠ[˜ÛYWÜÝˆJ‹‹‹Ùš^\™\ËØÚ\ØÛÜœ™XÝ™\ÜË˜Ø\ÙKšœÛÛˆŠJBˆ™^XÝ
˜ÛÜœ™XÝ™\ÜÈš^\™H\È˜[YŠNÂˆ][]WÝ[\]HHØ\ÙK™[]Y\ÖÌK˜ÛÛ™J
NÂˆ][š×Ý[\]HHØ\ÙK›[šÜÖÌK˜ÛÛ™J
NÂˆØ\ÙK™[]Y\ÈH
‹‘S•UWÐÓÕS•
Bˆ›X\
[™^[]HÂˆYˆ]ZYŽ™œ›ÛWÝLLŽ
ŒÌÌ
È[™^\ÈLLŽ
Kˆ˜[YNˆ›Ü›X]J“™X\‹]™\ÚÛ[]HÚ[™^Œ_HŠKˆ‹™[]WÝ[\]K˜ÛÛ™J
BˆJBˆ˜ÛÛXÝ

NÂˆØ\ÙK›[šÜÈH
‹“S’×ÐÓÕS•
Bˆ›X\
[™^Âˆ]ÛÝ\˜ÙHH[™^	HS•UWÐÓÕS•ÂˆÝ\\ŽŽ“[šÈÂˆœ›ÛNˆØ\ÙK™[]Y\ÖÜÛÝ\˜ÙWKšYˆÎˆØ\ÙK™[]Y\ÖÊÛÝ\˜ÙH
ÈJH	HS•UWÐÓÕS•KšYˆÛÛ›™XÝ[Û—ÚYˆ›Ü›X]J“‘PT‹U‘TÒÓ^Ú[™^ŒŸHŠKˆ‹›[š×Ý[\]K˜ÛÛ™J
BˆBˆJBˆ˜ÛÛXÝ

NÂˆ]Ø\ÙWÜ]H›Ü›X]J‹Ý\Û™X\‹]™\ÚÛ^ßK˜Ø\ÙKšœÛÛˆ‹]ZYŽ›™]×Ý

JNÂˆ]]]\H\Ž˜]]ÛX][Û—ØÛÛ^
Ø\ÙK	˜Ø\ÙWÜ]
NÂˆ][œØ]™YÙ\ØÜš\[ÛˆH•[›X\šÙY]\Ù\‹X]]Ü™Y›ÝHŽÂˆ\˜Ø\ÙK™\ØÜš\[ÛˆH[œØ]™YÙ\ØÜš\[Û‹š[Ê
NÂˆ\˜Ø\ÙWÜ]Ú[œ]H‹Ý\Û™^[™X\‹]™\ÚÛ˜Ø\ÙKšœÛÛˆ‹š[Ê
NÂ‚ˆ]XÝ[Û—ÜÝ\YHÝŽ[YNŽ’[œÝ[Ž››ÝÊ
NÂˆ\œ™\]Y\ÝØØ\ÙWØXÝ[ÛŠÝ\\ŽŽ”[™[™ÐØ\ÙPXÝ[ÛŽŽ“Ü[ŠNÂˆ]XÝ[Û—Ù[\ÙYÛœÈHXÝ[Û—ÜÝ\Y™[\ÙY

K˜\×Û˜[›ÜÊ
NÂˆ\ÜÙ\J\œ[™[™×ØØ\ÙWØXÝ[Û—ÜØØ[WØÛÛ™š\›X][ÛŠNÂˆ\ÜÙ\JX]Ú\ÈJˆ\œ[™[™×ØØ\ÙWØXÝ[Û‹ˆÛÛYJÝ\\ŽŽ”[™[™ÐØ\ÙPXÝ[ÛŽŽ“Ü[ŠBˆ
JNÂˆ\ÜÙ\JˆXÝ[Û—Ù[\ÙYÛœÈM—ÍÌÌˆ›™X\‹]™\ÚÛš[H8¡¤ˆÜ[ˆXÝ[ÛˆÛÚÈØXÝ[Û—Ù[\ÙYÛœßHœÈ‚ˆ
NÂ‚ˆ]ÛÛ^HYÝZNŽÛÛ^Ž™Y˜][

NÂˆ]]]œ˜[YHHYœ˜[YNŽ‘œ˜[YNŽ—Û™]×ÚÚ]\Ý

NÂˆ]ÈH™[™\—ÚXY\Ü×Ø\Ùœ˜[YJ	˜ÛÛ^	›]]\	›]]œ˜[YKŒ™XÎŽ›™]Ê
JNÂˆ]›Û\Bˆ™[™\—ÚXY\Ü×Ø\Ùœ˜[YJ	˜ÛÛ^	›]]\	›]]œ˜[YKKŒÈŒŒ™XÎŽ›™]Ê
JNÂˆ\ÜÙ\Jš[™ÚXY\Ü×Ý^ÜÚ[
	œ›Û\[žH[œØ]™YÚ[™Ù\ÈÚ[™HÜÝˆŠKš\×ÜÛÛYJ
JNÂˆ\ÜÙ\Jš[™ÚXY\Ü×Ý^ÜÚ[
	œ›Û\ÛÛ[YHÈÜ[ˆŠKš\×ÜÛÛYJ
JNÂˆ\ÜÙ\Jš[™ÚXY\Ü×Ý^ÜÚ[
	œ›Û\‘\ØØ\™[™Ü[ˆŠKš\×Û›Û™J
JNÂˆ]]][YHH‹ŒÈŒŒÂˆ]ÈHÛXÚ×ÚXY\Ü×Ýš\ÚX›WÝ^
ˆ	˜ÛÛ^	›]]\	›]]œ˜[YK	›]][YK	œ›Û\Ø[˜Ù[‹ˆ
NÂˆ\ÜÙ\J\œ[™[™×ØØ\ÙWØXÝ[Û‹š\×Û›Û™J
JNÂˆ\ÜÙ\Ù\HJ\˜Ø\ÙK™\ØÜš\[Û‹[œØ]™YÙ\ØÜš\[ÛŠNÂˆš[ˆJˆ“‘PT—Õ‘TÒÓÐÐTÑWÐPÕSÓˆ[]Y\Ï^ÑS•UWÐÓÕS•H[šÜÏ^ÓS’×ÐÓÕS•HXÝ[Û—Û\Ï^Î‹ŒßH›Û\ÜÚÝÛ]YHØ[˜Ù[Ü™\Ù\™\×ØØ\ÙO]YH‹ˆXÝ[Û—Ù[\ÙYÛœÈ\ÈÈWÌÌŒˆ
NÂˆB‚ˆÖÝ\ÝBˆ›ˆØ[˜Ù[ÛÜ[—ØØ\ÙWØÛÛ™š\›X][Û—Ü™\Ù\™\×Ý[œØ]™YÙY]Ê
HÂˆ]Ø\ÙNˆØ\ÙQš[HBˆÙ\™WÚœÛÛŽŽ™œ›ÛWÜÝŠ[˜ÛYWÜÝˆJ‹‹‹Ùš^\™\ËØÚ\ØÛÜœ™XÝ™\ÜË˜Ø\ÙKšœÛÛˆŠJBˆ™^XÝ
˜ÛÜœ™XÝ™\ÜÈš^\™H\ÈH˜[YØ\ÙHŠNÂˆ]ÜšYÚ[˜[Ý]HHØ\ÙK]K˜ÛÛ™J
NÂˆ]XÝ]™WÜ]H‹Ý\Ùš[K[Ü[‹XØ[˜Ù[XXÝ]™K˜Ø\ÙKšœÛÛˆŽÂˆ]]]\H\Ž˜]]ÛX][Û—ØÛÛ^
Ø\ÙKXÝ]™WÜ]
NÂˆ\˜Ø\ÙK™\ØÜš\[ÛˆH’ÙY\\È[œØ]™Y[˜[\Ý›ÝH‹š[Ê
NÂˆ\˜Ø\ÙWÜ]Ú[œ]HÛÛ˜Ø]Jˆ[ˆJÐT‘Ó×ÓPS’Q‘TÕÑTˆŠKˆ‹Ùš^\™\ËØÚ\ØÛÜœ™XÝ™\ÜË˜Ø\ÙKšœÛÛˆ‚ˆ
Bˆš[Ê
NÂ‚ˆ]ÛÛ^HYÝZNŽÛÛ^Ž™Y˜][

NÂˆ]]]œ˜[YHHYœ˜[YNŽ‘œ˜[YNŽ—Û™]×ÚÚ]\Ý

NÂˆ]]][YHHŒÂˆ]ÛÛ˜\ˆH™[™\—ÚXY\Ü×Ø\Ùœ˜[YJ	˜ÛÛ^	›]]\	›]]œ˜[YK[YK™XÎŽ›™]Ê
JNÂˆ]Ùš[HHÛXÚ×ÚXY\Ü×Ýš\ÚX›WÝ^
ˆ	˜ÛÛ^	›]]\	›]]œ˜[YK	›]][YK	ÛÛ˜\‹‘š[H‹ˆ
NÂˆ[YH
ÏHKŒÈŒŒÂˆ]Y[HH™[™\—ÚXY\Ü×Ø\Ùœ˜[YJ	˜ÛÛ^	›]]\	›]]œ˜[YK[YK™XÎŽ›™]Ê
JNÂˆ]ÜXÚÙ\—Ü™\]Y\ÝYHÛXÚ×ÚXY\Ü×Ýš\ÚX›WÝ^
ˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆ	›]][YKˆ	›Y[Kˆ“Ü[ˆØ\Ùx )ˆ‹ˆ
NÂˆØZ]Ù›Ü—ØØ\ÙWÛÜ[—Ù\™XÝÜžJ	›]]\	˜ÛÛ^
NÂˆ[YH
ÏHKŒÈŒŒÂˆ]XÚÙ\ˆH™[™\—ÚXY\Ü×Ø\Ùœ˜[YJ	˜ÛÛ^	›]]\	›]]œ˜[YK[YK™XÎŽ›™]Ê
JNÂˆ]Ù[XÝYÙš[HHÛXÚ×ÚXY\Ü×Ýš\ÚX›WÝ^
ˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆ	›]][YKˆ	œXÚÙ\‹ˆ˜ÛÜœ™XÝ™\ÜË˜Ø\ÙKšœÛÛˆ‹ˆ
NÂˆ]ØÛÛ™š\›X][Û—ØXÝ[Û—ÜÚ\\ÈHÛXÚ×ÚXY\Ü×Ýš\ÚX›WÝ^
ˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆ	›]][YKˆ	œÙ[XÝYÙš[Kˆ“Ü[ˆÙ[XÝYØ\ÙH‹ˆ
NÂˆ\ÜÙ\JX]Ú\ÈJˆ\œ[™[™×ØØ\ÙWØXÝ[Û‹ˆÛÛYJÝ\\ŽŽ”[™[™ÐØ\ÙPXÝ[ÛŽŽ“Ü[ŠBˆ
JNÂˆ[YH
ÏHKŒÈŒŒÂˆ]ÛÛ™š\›X][ÛˆBˆ™[™\—ÚXY\Ü×Ø\Ùœ˜[YJ	˜ÛÛ^	›]]\	›]]œ˜[YK[YK™XÎŽ›™]Ê
JNÂˆ\ÜÙ\Jˆš[™ÚXY\Ü×Ý^ÜÚ[
	˜ÛÛ™š\›X][Û‹Ø[˜Ù[ŠKš\×ÜÛÛYJ
Kˆ“Ü[ˆÛÛ™š\›X][Ûˆ^ˆÎßH‹ˆÛÛXÝÚXY\Ü×Ý^Ê	˜ÛÛ™š\›X][ÛŠBˆ
NÂˆ]ØY\—ØØ[˜Ù[HÛXÚ×ÚXY\Ü×Ýš\ÚX›WÝ^
ˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆ	›]][YKˆ	˜ÛÛ™š\›X][Û‹ˆØ[˜Ù[‹ˆ
NÂ‚ˆ\ÜÙ\J\œ[™[™×ØØ\ÙWØXÝ[Û‹š\×Û›Û™J
JNÂˆ\ÜÙ\Ù\HJ\˜Ø\ÙK]KÜšYÚ[˜[Ý]JNÂˆ\ÜÙ\Ù\HJ\˜Ø\ÙK™\ØÜš\[Û‹’ÙY\\È[œØ]™Y[˜[\Ý›ÝHŠNÂˆ\ÜÙ\Ù\HJ\˜Ø\ÙWÜ]XÝ]™WÜ]
NÂˆ\ÜÙ\JX\˜Ø\ÙWÜ]Ú[œ]š\×Ù[\J
JNÂˆ\ÜÙ\J\š\×Ý[œØ]™YØÚ[™Ù\Ê
JNÂˆ\ÜÙ\Û™HJ\œÝ]\ËÐTÑHÐQQŠNÂˆB‚ˆÖÝ\ÝBˆ›ˆš[WÛY[WÛÜ[—ØØ\ÙWÜ™[XZ[œ×ØXØÙ\ÜÚX›WÚ[—ØÛÛ\XÝÝÚ[™ÝÊ
HÂˆ]Ø\ÙNˆØ\ÙQš[HBˆÙ\™WÚœÛÛŽŽ™œ›ÛWÜÝŠ[˜ÛYWÜÝˆJ‹‹‹Ùš^\™\ËØÚ\ØÛÜœ™XÝ™\ÜË˜Ø\ÙKšœÛÛˆŠJBˆ™^XÝ
˜ÛÜœ™XÝ™\ÜÈš^\™H\ÈH˜[YØ\ÙHŠNÂˆ]]]\H\Ž˜]]ÛX][Û—ØÛÛ^
Ø\ÙK‹Ý\Ùš[K[Y[KXÛÛ\XÝ˜Ø\ÙKšœÛÛˆŠNÂˆ\˜Ø\ÙK™\ØÜš\[ÛˆH•[œØ]™YÛÛ\XÝ]Ú[™ÝÈY]‹š[Ê
NÂˆ\˜Ø\ÙWÜ]Ú[œ]HÛÛ˜Ø]Jˆ[ˆJÐT‘Ó×ÓPS’Q‘TÕÑTˆŠKˆ‹Ùš^\™\ËØÚ\ØÛÜœ™XÝ™\ÜË˜Ø\ÙKšœÛÛˆ‚ˆ
Bˆš[Ê
NÂ‚ˆ]ÛÛ^HYÝZNŽÛÛ^Ž™Y˜][

NÂˆ]]]œ˜[YHHYœ˜[YNŽ‘œ˜[YNŽ—Û™]×ÚÚ]\Ý

NÂˆ]]][YHHŒÂˆ]šY]ÜÜHYÝZNŽ™XÌŠLŒLŒ
NÂˆ]ÛÛ˜\ˆH™[™\—ÚXY\Ü×Ø\Ùœ˜[YWØ]
ˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆ[YKˆ™XÎŽ›™]Ê
KˆšY]ÜÜˆ
NÂˆ]š[WØ]ÛˆHš[™ÚXY\Ü×Ý^ÜÚ[
	ÛÛ˜\‹‘š[HŠBˆ™^XÝ
‘š[HY[H™[XZ[œÈš\ÚX›H]ÛÛ\XÝÚYŠNÂˆ\ÜÙ\JYÝZNŽ”™XÝŽ™œ›ÛWÛZ[—ÜÚ^™JYÝZNŽ”ÜÌŽŽ–‘T“ËšY]ÜÜ
K˜ÛÛZ[œÊš[WØ]ÛŠJNÂˆ[YH
ÏHKŒÈŒŒÂˆ™[™\—ÚXY\Ü×Ø\Ùœ˜[YWØ]
ˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆ[YKˆ™XÈVÂˆYÝZNŽ‘]™[Ž”Ú[\“[Ý™Y
š[WØ]ÛŠKˆYÝZNŽ‘]™[Ž”Ú[\]ÛˆÂˆÜÎˆš[WØ]Û‹ˆ]ÛŽˆYÝZNŽ”Ú[\]ÛŽŽ”š[X\žKˆ™\ÜÙYˆYKˆ[ÙYšY\œÎˆYÝZNŽ“[ÙYšY\œÎŽ™Y˜][

KˆKˆKˆšY]ÜÜˆ
NÂˆ[YH
ÏHKŒÈŒŒÂˆ™[™\—ÚXY\Ü×Ø\Ùœ˜[YWØ]
ˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆ[YKˆ™XÈVÙYÝZNŽ‘]™[Ž”Ú[\]ÛˆÂˆÜÎˆš[WØ]Û‹ˆ]ÛŽˆYÝZNŽ”Ú[\]ÛŽŽ”š[X\žKˆ™\ÜÙYˆ˜[ÙKˆ[ÙYšY\œÎˆYÝZNŽ“[ÙYšY\œÎŽ™Y˜][

KˆWKˆšY]ÜÜˆ
NÂˆ[YH
ÏHKŒÈŒŒÂˆ]Y[HH™[™\—ÚXY\Ü×Ø\Ùœ˜[YWØ]
ˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆ[YKˆ™XÎŽ›™]Ê
KˆšY]ÜÜˆ
NÂˆ]Ü[—ØØ\ÙHHš[™ÚXY\Ü×Ý^ÜÚ[
	›Y[K“Ü[ˆØ\Ùx )ˆŠBˆ™^XÝ
“Ü[ˆØ\ÙH™[XZ[œÈ]˜Z[X›H[ˆHÛÛ\XÝš[HY[HŠNÂˆ\ÜÙ\JˆYÝZNŽ”™XÝŽ™œ›ÛWÛZ[—ÜÚ^™JYÝZNŽ”ÜÌŽŽ–‘T“ËšY]ÜÜ
K˜ÛÛZ[œÊÜ[—ØØ\ÙJKˆ“Ü[ˆØ\ÙHY[H][H™[XZ[œÈ[œÚYHHÛÛ\XÝšY]ÜÜ‚ˆ
NÂˆ]ÜXÚÙ\—ÛÜ[™YHÛXÚ×ÚXY\Ü×Ýš\ÚX›WÝ^Ø]
ˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆ	›]][YKˆ	›Y[Kˆ“Ü[ˆØ\Ùx )ˆ‹ˆšY]ÜÜˆ
NÂˆØZ]Ù›Ü—ØØ\ÙWÛÜ[—Ù\™XÝÜžJ	›]]\	˜ÛÛ^
NÂˆ[YH
ÏHKŒÈŒŒÂˆ]XÚÙ\ˆH™[™\—ÚXY\Ü×Ø\Ùœ˜[YWØ]
ˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆ[YKˆ™XÎŽ›™]Ê
KˆšY]ÜÜˆ
NÂˆ\ÜÙ\Jˆš[™ÚXY\Ü×Ý^ÜÚ[
	œXÚÙ\‹ÚÛÜÙHH”ÓÓˆØ\ÙHš[HŠKš\×ÜÛÛYJ
Kˆ˜ÛÛ\XÝØ\ÙHXÚÙ\ˆ^ˆÎßH‹ˆÛÛXÝÚXY\Ü×Ý^Ê	œXÚÙ\ŠBˆ
NÂˆ]Ù[XÝYÙš[HHÛXÚ×ÚXY\Ü×Ýš\ÚX›WÝ^Ø]
ˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆ	›]][YKˆ	œXÚÙ\‹ˆ˜ÛÜœ™XÝ™\ÜË˜Ø\ÙKšœÛÛˆ‹ˆšY]ÜÜˆ
NÂˆ]ØÛÛ™š\›X][Û—ØXÝ[Û—ÜÚ\\ÈHÛXÚ×ÚXY\Ü×Ýš\ÚX›WÝ^Ø]
ˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆ	›]][YKˆ	œÙ[XÝYÙš[Kˆ“Ü[ˆÙ[XÝYØ\ÙH‹ˆšY]ÜÜˆ
NÂˆ\ÜÙ\JX]Ú\ÈJˆ\œ[™[™×ØØ\ÙWØXÝ[Û‹ˆÛÛYJÝ\\ŽŽ”[™[™ÐØ\ÙPXÝ[ÛŽŽ“Ü[ŠBˆ
JNÂˆ[YH
ÏHKŒÈŒŒÂˆ]ÛÛ™š\›X][ÛˆH™[™\—ÚXY\Ü×Ø\Ùœ˜[YWØ]
ˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆ[YKˆ™XÎŽ›™]Ê
KˆšY]ÜÜˆ
NÂˆ]›Û\Hš[™ÚXY\Ü×Ý^ÜÚ[
ˆ	˜ÛÛ™š\›X][Û‹ˆ•\ÈØ\ÙH\È[œØ]™YÚ[™Ù\Ëˆ\ØØ\™[H[™ÛÛ[YOÈ‹ˆ
Bˆ™^XÝ
˜ÛÛ\XÝÜ[ˆØ\ÙH›ÝÈ™\Ù\™\ÈH[œØ]™YXÚ[™ÙHÛÛ™š\›X][ÛˆŠNÂˆ\ÜÙ\JˆYÝZNŽ”™XÝŽ™œ›ÛWÛZ[—ÜÚ^™JYÝZNŽ”ÜÌŽŽ–‘T“ËšY]ÜÜ
K˜ÛÛZ[œÊ›Û\
Kˆ[œØ]™YXÚ[™ÙHÛÛ™š\›X][Ûˆ™[XZ[œÈ[œÚYHHÛÛ\XÝšY]ÜÜ‚ˆ
NÂˆ]\ØØ\™Hš[™ÚXY\Ü×Ý^ÜÚ[
	˜ÛÛ™š\›X][Û‹‘\ØØ\™[™Ü[ˆŠBˆ™^XÝ
“Ü[ˆØ\ÙHÛÛ™š\›X][ÛˆXÝ[Ûˆ\Èš\ÚX›HŠNÂˆ\ÜÙ\JˆYÝZNŽ”™XÝŽ™œ›ÛWÛZ[—ÜÚ^™JYÝZNŽ”ÜÌŽŽ–‘T“ËšY]ÜÜ
K˜ÛÛZ[œÊ\ØØ\™
Kˆ™\ØØ\™X[™[Ü[ˆXÝ[Ûˆ™[XZ[œÈ[œÚYHHÛÛ\XÝšY]ÜÜ‚ˆ
NÂˆ[YH
ÏHKŒÈŒŒÂˆ™[™\—ÚXY\Ü×Ø\Ùœ˜[YWØ]
ˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆ[YKˆ™XÈVÂˆYÝZNŽ‘]™[Ž”Ú[\“[Ý™Y
\ØØ\™
KˆYÝZNŽ‘]™[Ž”Ú[\]ÛˆÂˆÜÎˆ\ØØ\™ˆ]ÛŽˆYÝZNŽ”Ú[\]ÛŽŽ”š[X\žKˆ™\ÜÙYˆYKˆ[ÙYšY\œÎˆYÝZNŽ“[ÙYšY\œÎŽ™Y˜][

KˆKˆKˆšY]ÜÜˆ
NÂˆ[YH
ÏHKŒÈŒŒÂˆ™[™\—ÚXY\Ü×Ø\Ùœ˜[YWØ]
ˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆ[YKˆ™XÈVÙYÝZNŽ‘]™[Ž”Ú[\]ÛˆÂˆÜÎˆ\ØØ\™ˆ]ÛŽˆYÝZNŽ”Ú[\]ÛŽŽ”š[X\žKˆ™\ÜÙYˆ˜[ÙKˆ[ÙYšY\œÎˆYÝZNŽ“[ÙYšY\œÎŽ™Y˜][

KˆWKˆšY]ÜÜˆ
NÂˆØZ]Ù›Ü—ØØ\ÙWÛØY
	›]]\	˜ÛÛ^
NÂˆ\ÜÙ\J\œ[™[™×ØØ\ÙWØXÝ[Û‹š\×Û›Û™J
JNÂˆ\ÜÙ\Ù\HJ\˜Ø\ÙWÜ]\˜Ø\ÙWÜ]Ú[œ]
NÂˆ\ÜÙ\Ù\HJ\˜Ø\ÙK™[]Y\Ë›[Š
K
NÂˆ\ÜÙ\Ù\HJ\˜Ø\ÙK›[šÜË›[Š
K
NÂˆ\ÜÙ\Ù\HJ\œÝ]\ËÐTÑHÐQQŠNÂˆ\ÜÙ\JX\š\×Ý[œØ]™YØÚ[™Ù\Ê
JNÂˆB‚ˆÖÝ\ÝBˆ›ˆ˜Z[YÛÜ[—ØØ\ÙWÚÙY\×ÝWØXÝ]™WØØ\ÙWØ[™Ü™\Ü×ÝWØ˜YÜ]

HÂˆ]Ø\ÙNˆØ\ÙQš[HBˆÙ\™WÚœÛÛŽŽ™œ›ÛWÜÝŠ[˜ÛYWÜÝˆJ‹‹‹Ùš^\™\ËØÚ\ØÛÜœ™XÝ™\ÜË˜Ø\ÙKšœÛÛˆŠJBˆ™^XÝ
˜ÛÜœ™XÝ™\ÜÈš^\™H\ÈH˜[YØ\ÙHŠNÂˆ]ÜšYÚ[˜[Ý]HHØ\ÙK]K˜ÛÛ™J
NÂˆ]ÜšYÚ[˜[Ù\ØÜš\[ÛˆHØ\ÙK™\ØÜš\[Û‹˜ÛÛ™J
NÂˆ]ÜšYÚ[˜[Ù[]WØÛÝ[HØ\ÙK™[]Y\Ë›[Š
NÂˆ]XÝ]™WÜ]HÝŽ™[ŽŽ[\Ù\Š
Kš›Ú[Š›Ü›X]Jˆ˜\˜Ú[›ÝX›ÛÚËXXÝ]™KXØ\ÙK^ßK˜Ø\ÙKšœÛÛˆ‹ˆ]ZYŽ›™]×Ý

Bˆ
JNÂˆ][˜[YÜ]HÝŽ™[ŽŽ[\Ù\Š
Kš›Ú[Š›Ü›X]Jˆ˜\˜Ú[›ÝX›ÛÚËZ[˜[YXØ\ÙK^ßK˜Ø\ÙKšœÛÛˆ‹ˆ]ZYŽ›™]×Ý

Bˆ
JNÂˆ]XÝ]™WÜ]ÜÝš[™ÈHXÝ]™WÜ]×ÜÝš[™×ÛÜÜÞJ
Kš[×ÛÝÛ™Y

NÂˆ][˜[YÜ]ÜÝš[™ÈH[˜[YÜ]×ÜÝš[™×ÛÜÜÞJ
Kš[×ÛÝÛ™Y

NÂˆÝŽ™œÎŽÜš]J	š[˜[YÜ]ˆžÈ\È\È›ÝHØ\ÙHš[HHŠBˆ™^XÝ
Üš]H[˜[YØ\ÙHš^\™HŠNÂ‚ˆ]]]\H\Ž˜]]ÛX][Û—ØÛÛ^
Ø\ÙK	˜XÝ]™WÜ]ÜÝš[™ÊNÂˆ\˜Ø\ÙWÜ]Ú[œ]H[˜[YÜ]ÜÝš[™Ë˜ÛÛ™J
NÂˆ\œ™\]Y\ÝØØ\ÙWØXÝ[ÛŠÝ\\ŽŽ”[™[™ÐØ\ÙPXÝ[ÛŽŽ“Ü[ŠNÂˆ]ÛÛ^HYÝZNŽÛÛ^Ž™Y˜][

NÂˆØZ]Ù›Ü—ØØ\ÙWÛØY
	›]]\	˜ÛÛ^
NÂ‚ˆ\ÜÙ\J\œÝ]\ËœÝ\×ÝÚ]
“ÐQRSQ0­ÈŠJNÂˆ\ÜÙ\J\œÝ]\Ë˜ÛÛZ[œÊšÙ^H]\Ý™HHÝš[™ÈŠJNÂˆ\ÜÙ\Ù\HJ\˜Ø\ÙK]KÜšYÚ[˜[Ý]JNÂˆ\ÜÙ\Ù\HJ\˜Ø\ÙK™\ØÜš\[Û‹ÜšYÚ[˜[Ù\ØÜš\[ÛŠNÂˆ\ÜÙ\Ù\HJ\˜Ø\ÙK™[]Y\Ë›[Š
KÜšYÚ[˜[Ù[]WØÛÝ[
NÂˆ\ÜÙ\Ù\HJ\˜Ø\ÙWÜ]XÝ]™WÜ]ÜÝš[™ÊNÂˆ\ÜÙ\Ù\HJ\˜Ø\ÙWÜ]Ú[œ][˜[YÜ]ÜÝš[™ÊNÂˆ\ÜÙ\J\œ[™[™×ØØ\ÙWØXÝ[Û‹š\×Û›Û™J
JNÂˆ\ÜÙ\JX\š\×Ý[œØ]™YØÚ[™Ù\Ê
JNÂˆ]]]œ˜[YHHYœ˜[YNŽ‘œ˜[YNŽ—Û™]×ÚÚ]\Ý

NÂˆ]Ú\\ÈH™[™\—ÚXY\Ü×Ø\Ùœ˜[YJ	˜ÛÛ^	›]]\	›]]œ˜[YKŒ™XÎŽ›™]Ê
JNÂˆ\ÜÙ\Jˆš[™ÚXY\Ü×Ý^ÜÚ[
	œÚ\\Ë“ÐQRSQ0­ÈŠKš\×ÜÛÛYJ
Kˆ™˜Z[Y[Ü[ˆ™YY˜XÚÈ]\Ý™Hš\ÚX›H[ˆH\œ˜[YH‚ˆ
NÂ‚ˆÝŽ™œÎŽœ™[[Ý™WÙš[J	š[˜[YÜ]
K™^XÝ
œ™[[Ý™H[˜[YØ\ÙHš^\™HŠNÂˆB‚ˆÖÝ\ÝBˆÖÚYÛ›Ü™HH›ÜZ[ˆZPˆ]K\\œÙH˜Z[\™H[™Ø\ÙK[ØY\ˆ™\ÜÛœÚ]™[™\ÜÈÝ™\ÜÈ—Bˆ›ˆ\™ÙWÛX[›Ü›YYØØ\ÙWÛØYÚÙY\×ØXÝ]™WØØ\ÙWØ[™ÝZWÜ™\ÜÛœÚ]™J
HÂˆ\ÙHÝŽš[ÎŽ•Üš]H\ÈÎÂ‚ˆÛÛœÝVSÐQÐ–UTÎˆ\Ú^™HH
ˆL
ˆLÂˆÛÛœÝRWÑ”SQWÐ•QÑUÓ”ÎˆLLŽHM—ÍÌÌÂˆ]\™XÝÜžHHÝŽ™[ŽŽ[\Ù\Š
Kš›Ú[Š›Ü›X]Jˆ˜\˜Ú[›ÝX›ÛÚË[\™ÙK[X[›Ü›YYXØ\ÙK^ßH‹ˆ]ZYŽ›™]×Ý

Bˆ
JNÂˆ]ØÛX[\H[\Ü˜\žPØ\ÙQ\™XÝÜžJ\™XÝÜžK˜ÛÛ™J
JNÂˆÝŽ™œÎŽ˜Ü™X]WÙ\—Ø[
	™\™XÝÜžJK™^XÝ
˜Ü™X]HX[›Ü›YYØ\ÙH\™XÝÜžHŠNÂˆ]X[›Ü›YYÜ]H\™XÝÜžKš›Ú[Š›]KY˜Z[\™K˜Ø\ÙKšœÛÛˆŠNÂˆ]š[HHÝŽ™œÎŽ‘š[NŽ˜Ü™X]J	›X[›Ü›YYÜ]
K™^XÝ
˜Ü™X]HX[›Ü›YYØ\ÙHŠNÂˆ]]]Üš]\ˆHÝŽš[ÎŽY•Üš]\ŽŽ›™]Êš[JNÂˆÜš]\‚ˆÜš]WØ[
œˆÈžÈ]HŽˆˆˆÊBˆ™^XÝ
Üš]H”ÓÓˆ™Yš^ŠNÂˆ]^[ØYHØ‰ØIÎÈ
ˆLNÂˆ›ÜˆÈ[ˆ‹ŠVSÐQÐ–UTÈÈ^[ØY›[Š
JHÂˆÜš]\‹Üš]WØ[
	œ^[ØY
K™^XÝ
Üš]H\™ÙH”ÓÓˆÝš[™ÈŠNÂˆBˆÜš]\‚ˆÜš]WØ[
œˆÈˆ‹™[]Y\ÈŽ–×_H˜Z[[™ËZ[˜[YY]HˆÊBˆ™^XÝ
Üš]H]H”ÓÓˆ\œÙH\œ›ÜˆŠNÂˆÜš]\‹™›\Ú

K™^XÝ
™›\ÚX[›Ü›YYØ\ÙHŠNÂˆ›Ü
Üš]\ŠNÂˆ]š^\™WØž]\ÈHÝŽ™œÎŽ›Y]Y]J	›X[›Ü›YYÜ]
Bˆ™^XÝ
œ™XYX[›Ü›YYØ\ÙHÚ^™HŠBˆ›[Š
NÂ‚ˆ][š]X[ØØ\ÙNˆØ\ÙQš[HBˆÙ\™WÚœÛÛŽŽ™œ›ÛWÜÝŠ[˜ÛYWÜÝˆJ‹‹‹Ùš^\™\ËØÚ\ØÛÜœ™XÝ™\ÜË˜Ø\ÙKšœÛÛˆŠJBˆ™^XÝ
˜ÛÜœ™XÝ™\ÜÈš^\™H\œÙ\ÈŠNÂˆ]ÜšYÚ[˜[Ý]HH[š]X[ØØ\ÙK]K˜ÛÛ™J
NÂˆ]ÜšYÚ[˜[Ù[]Y\ÈH[š]X[ØØ\ÙK™[]Y\Ë›[Š
NÂˆ]ÜšYÚ[˜[Û[šÜÈH[š]X[ØØ\ÙK›[šÜË›[Š
NÂˆ]XÝ]™WÜ]H\™XÝÜžKš›Ú[Š˜XÝ]™K˜Ø\ÙKšœÛÛˆŠNÂˆ]XÝ]™WÜ]HXÝ]™WÜ]×ÜÝš[™×ÛÜÜÞJ
Kš[×ÛÝÛ™Y

NÂˆ]][\YÜ]HX[›Ü›YYÜ]×ÜÝš[™×ÛÜÜÞJ
Kš[×ÛÝÛ™Y

NÂˆ]]]\H\Ž˜]]ÛX][Û—ØÛÛ^
[š]X[ØØ\ÙK	˜XÝ]™WÜ]
NÂˆ\˜Ø\ÙWÜ]Ú[œ]H][\YÜ]˜ÛÛ™J
NÂˆ]ÛÛ^HYÝZNŽÛÛ^Ž™Y˜][

NÂˆ]]]œ˜[YHHYœ˜[YNŽ‘œ˜[YNŽ—Û™]×ÚÚ]\Ý

NÂˆ]šY]ÜÜHYÝZNŽ™XÌŠLŒLŒ
NÂˆ]]][YHHŒÂˆ]ÛÛ˜\ˆH™[™\—ÚXY\Ü×Ø\Ùœ˜[YWØ]
ˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆ[YKˆ™XÎŽ›™]Ê
KˆšY]ÜÜˆ
NÂˆ]Ùš[HHÛXÚ×ÚXY\Ü×Ýš\ÚX›WÝ^Ø]
ˆ	˜ÛÛ^	›]]\	›]]œ˜[YK	›]][YK	ÛÛ˜\‹‘š[H‹šY]ÜÜˆ
NÂˆ]Y[HH™[™\—ÚXY\Ü×Ø\Ùœ˜[YWØ]
ˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆ[YKˆ™XÎŽ›™]Ê
KˆšY]ÜÜˆ
NÂˆ]ÛÜ[ˆHÛXÚ×ÚXY\Ü×Ýš\ÚX›WÝ^Ø]
ˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆ	›]][YKˆ	›Y[Kˆ“Ü[ˆØ\Ùx )ˆ‹ˆšY]ÜÜˆ
NÂˆØZ]Ù›Ü—ØØ\ÙWÛÜ[—Ù\™XÝÜžJ	›]]\	˜ÛÛ^
NÂˆ[YH
ÏHKŒÈŒŒÂˆ]XÚÙ\ˆH™[™\—ÚXY\Ü×Ø\Ùœ˜[YWØ]
ˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆ[YKˆ™XÎŽ›™]Ê
KˆšY]ÜÜˆ
NÂˆ]Ù[XÝYHÛXÚ×ÚXY\Ü×Ýš\ÚX›WÝ^Ø]
ˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆ	›]][YKˆ	œXÚÙ\‹ˆ›]KY˜Z[\™K˜Ø\ÙKšœÛÛˆ‹ˆšY]ÜÜˆ
NÂˆ]ØYÜÝ\YHÝŽ[YNŽ’[œÝ[Ž››ÝÊ
NÂˆ]ÛØYHÛXÚ×ÚXY\Ü×Ýš\ÚX›WÝ^Ø]
ˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆ	›]][YKˆ	œÙ[XÝYˆ“Ü[ˆÙ[XÝYØ\ÙH‹ˆšY]ÜÜˆ
NÂˆ\ÜÙ\J\˜Ø\ÙWÛØYÝÛÜšÙ\‹š\×ÜÛÛYJ
JNÂ‚ˆ]XY[™HHÝŽ[YNŽ’[œÝ[Ž››ÝÊ
H
ÈÝŽ[YNŽ‘\˜][ÛŽŽ™œ›ÛWÜÙXÜÊLŒ
NÂˆ]]]œ˜[YWØÛÝ[H\Ú^™NÂˆ]]]X^Ùœ˜[YWÛœÈHLLŽÂˆÚ[H\˜Ø\ÙWÛØYÝÛÜšÙ\‹š\×ÜÛÛYJ
HÂˆ\ÜÙ\JˆÝŽ[YNŽ’[œÝ[Ž››ÝÊ
HXY[™Kˆ›\™ÙHX[›Ü›YYØ\ÙHØYÛÛ\]\ÈÚ][ˆLŒÙXÛÛ™È‚ˆ
NÂˆÝŽ™XYŽœÛY\
ÝŽ[YNŽ‘\˜][ÛŽŽ™œ›ÛWÛZ[\ÊŠJNÂˆ[YH
ÏHKŒÈŒŒÂˆ]Ý\YHÝŽ[YNŽ’[œÝ[Ž››ÝÊ
NÂˆ]Ú\\ÈH™[™\—ÚXY\Ü×Ø\Ùœ˜[YWØ]
ˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆ[YKˆ™XÎŽ›™]Ê
KˆšY]ÜÜˆ
NÂˆX^Ùœ˜[YWÛœÈHX^Ùœ˜[YWÛœË›X^
Ý\Y™[\ÙY

K˜\×Û˜[›ÜÊ
JNÂˆœ˜[YWØÛÝ[
ÏHNÂˆYˆ\˜Ø\ÙWÛØYÝÛÜšÙ\‹š\×ÜÛÛYJ
HÂˆ\ÜÙ\Jˆš[™ÚXY\Ü×Ý^ÜÚ[
	œÚ\\Ë“Ü[š[™ÈØ\ÙHŠKš\×ÜÛÛYJ
Kˆ›ØY[™È™YY˜XÚÈÝ^\Èš\ÚX›H\š[™È\œÙH‚ˆ
NÂˆBˆB‚ˆ\ÜÙ\J\œÝ]\ËœÝ\×ÝÚ]
“ÐQRSQ0­ÈŠKžßH‹\œÝ]\ÊNÂˆ\ÜÙ\Ù\HJ\˜Ø\ÙK]KÜšYÚ[˜[Ý]JNÂˆ\ÜÙ\Ù\HJ\˜Ø\ÙK™[]Y\Ë›[Š
KÜšYÚ[˜[Ù[]Y\ÊNÂˆ\ÜÙ\Ù\HJ\˜Ø\ÙK›[šÜË›[Š
KÜšYÚ[˜[Û[šÜÊNÂˆ\ÜÙ\Ù\HJ\˜Ø\ÙWÜ]XÝ]™WÜ]
NÂˆ\ÜÙ\Ù\HJ\˜Ø\ÙWÜ]Ú[œ]][\YÜ]
NÂˆ\ÜÙ\JˆX^Ùœ˜[YWÛœÈRWÑ”SQWÐ•QÑUÓ”Ëˆ˜Ø\ÙK[Ü[ˆ˜Z[\™HÛ[™Èœ˜[YHÛÚÈÛX^Ùœ˜[YWÛœßHœÈ‚ˆ
NÂˆ\ÜÙ\Jœ˜[YWØÛÝ[ˆ
NÂˆš[ˆJˆÐTÑWÓÔS—ÓPS“Ô“QQÓT‘ÑHž]\Ï^Ùš^\™WØž]\ßH^[ØYØž]\Ï^ÔVSÐQÐ–UTßH[\ÙYÛ\Ï^ßHZWÙœ˜[Y\Ï^Ùœ˜[YWØÛÝ[HX^ÝZWÙœ˜[YWÛœÏ^ÛX^Ùœ˜[YWÛœßHØ\ÙWÜ™\Ù\™Y]YH‹ˆØYÜÝ\Y™[\ÙY

K˜\×ÛZ[\Ê
Bˆ
NÂˆB‚ˆÖÝ\ÝBˆ›ˆÛÛ\XÝÙš[WÛÜ[—Ù˜Z[\™WÚÙY\×ØØ\ÙWØ[™Ù^ÜÙ\×Ü™XÛÝ™\žWØÛÛ›ÛÊ
HÂˆ]\™XÝÜžHHÝŽ™[ŽŽ[\Ù\Š
Kš›Ú[Š›Ü›X]Jˆ˜\˜Ú[›ÝX›ÛÚËXÛÛ\XÝ[Ü[‹Y˜Z[\™K^ßH‹ˆ]ZYŽ›™]×Ý

Bˆ
JNÂˆ]ØÛX[\H[\Ü˜\žPØ\ÙQ\™XÝÜžJ\™XÝÜžK˜ÛÛ™J
JNÂˆÝŽ™œÎŽ˜Ü™X]WÙ\—Ø[
	™\™XÝÜžJK™^XÝ
˜Ü™X]HÛÛ\XÝÜ[‹Y˜Z[\™H\™XÝÜžHŠNÂˆ][˜[YÜ]H\™XÝÜžKš›Ú[Š˜œ›ÚÙ[‹˜Ø\ÙKšœÛÛˆŠNÂˆÝŽ™œÎŽÜš]J	š[˜[YÜ]ˆžÈœ›ÚÙ[ˆØ\ÙHHŠK™^XÝ
Üš]HX[›Ü›YYØ\ÙHŠNÂˆ]XÝ]™WÜ]H\™XÝÜžKš›Ú[Š˜XÝ]™K˜Ø\ÙKšœÛÛˆŠNÂˆ]Ø\ÙNˆØ\ÙQš[HBˆÙ\™WÚœÛÛŽŽ™œ›ÛWÜÝŠ[˜ÛYWÜÝˆJ‹‹‹Ùš^\™\ËØÚ\ØÛÜœ™XÝ™\ÜË˜Ø\ÙKšœÛÛˆŠJBˆ™^XÝ
˜ÛÜœ™XÝ™\ÜÈš^\™H\ÈH˜[YØ\ÙHŠNÂˆ]ÜšYÚ[˜[Ý]HHØ\ÙK]K˜ÛÛ™J
NÂˆ]]]\H\Ž˜]]ÛX][Û—ØÛÛ^
Ø\ÙK	˜XÝ]™WÜ]×ÜÝš[™×ÛÜÜÞJ
JNÂˆ]ÛÛ^HYÝZNŽÛÛ^Ž™Y˜][

NÂˆ]]]œ˜[YHHYœ˜[YNŽ‘œ˜[YNŽ—Û™]×ÚÚ]\Ý

NÂˆ]šY]ÜÜHYÝZNŽ™XÌŠLŒLŒ
NÂˆ]]][YHHŒÂ‚ˆ]ÛÛ˜\ˆH™[™\—ÚXY\Ü×Ø\Ùœ˜[YWØ]
ˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆ[YKˆ™XÎŽ›™]Ê
KˆšY]ÜÜˆ
NÂˆ]Ùš[HHÛXÚ×ÚXY\Ü×Ýš\ÚX›WÝ^Ø]
ˆ	˜ÛÛ^	›]]\	›]]œ˜[YK	›]][YK	ÛÛ˜\‹‘š[H‹šY]ÜÜˆ
NÂˆ]Y[HH™[™\—ÚXY\Ü×Ø\Ùœ˜[YWØ]
ˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆ[YKˆ™XÎŽ›™]Ê
KˆšY]ÜÜˆ
NÂˆ]ÛÜ[ˆHÛXÚ×ÚXY\Ü×Ýš\ÚX›WÝ^Ø]
ˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆ	›]][YKˆ	›Y[Kˆ“Ü[ˆØ\Ùx )ˆ‹ˆšY]ÜÜˆ
NÂˆØZ]Ù›Ü—ØØ\ÙWÛÜ[—Ù\™XÝÜžJ	›]]\	˜ÛÛ^
NÂˆ[YH
ÏHKŒÈŒŒÂˆ]XÚÙ\ˆH™[™\—ÚXY\Ü×Ø\Ùœ˜[YWØ]
ˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆ[YKˆ™XÎŽ›™]Ê
KˆšY]ÜÜˆ
NÂˆ]Ù[XÝYHÛXÚ×ÚXY\Ü×Ýš\ÚX›WÝ^Ø]
ˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆ	›]][YKˆ	œXÚÙ\‹ˆ˜œ›ÚÙ[‹˜Ø\ÙKšœÛÛˆ‹ˆšY]ÜÜˆ
NÂˆ]ÛÜ[—ÜÙ[XÝYHÛXÚ×ÚXY\Ü×Ýš\ÚX›WÝ^Ø]
ˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆ	›]][YKˆ	œÙ[XÝYˆ“Ü[ˆÙ[XÝYØ\ÙH‹ˆšY]ÜÜˆ
NÂˆØZ]Ù›Ü—ØØ\ÙWÛØY
	›]]\	˜ÛÛ^
NÂ‚ˆ\ÜÙ\J\œÝ]\ËœÝ\×ÝÚ]
“ÐQRSQ0­ÈŠJNÂˆ\ÜÙ\Ù\HJ\˜Ø\ÙK]KÜšYÚ[˜[Ý]JNÂˆ\ÜÙ\Ù\HJ\˜Ø\ÙWÜ]XÝ]™WÜ]×ÜÝš[™×ÛÜÜÞJ
JNÂˆ]˜Z[YH™[™\—ÚXY\Ü×Ø\Ùœ˜[YWØ]
ˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆ[YKˆ™XÎŽ›™]Ê
KˆšY]ÜÜˆ
NÂˆ›ÜˆÛÛ›Û[ˆÈ‘š[H‹“Ü[ˆØ\ÙH—HÂˆ\ÜÙ\Jˆš[™ÚXY\Ü×Ý^ÜÚ[
	™˜Z[YÛÛ›Û
Kš\×ÜÛÛYJ
Kˆ˜ÛÛ\XÝ˜Z[\™H™XÛÝ™\žHÙY\ÈØÛÛ›ÛßH]˜Z[X›NˆÎßH‹ˆÛÛXÝÚXY\Ü×Ý^Ê	™˜Z[Y
Bˆ
NÂˆBˆ\ÜÙ\Jˆš[™ÚXY\Ü×Ý^ÜÚ[
	™˜Z[Y“ÐQRSQ0­ÈŠKš\×ÜÛÛYJ
Kˆ˜ÛÛ\XÝš[H8¡¤ˆÜ[ˆ˜Z[\™HÝ^\Èš\ÚX›NˆÎßH‹ˆÛÛXÝÚXY\Ü×Ý^Ê	™˜Z[Y
Bˆ
NÂˆB‚ˆÖÝ\ÝBˆ›ˆÛÛ\XÝÙš[WÛÜ[—Ü™XÛÝ™\œ×ÝÚ[—ÜÙ[XÝYØØ\ÙWÙ\Ø\X\œÊ
HÂˆ]\™XÝÜžHHÝŽ™[ŽŽ[\Ù\Š
Kš›Ú[Š›Ü›X]Jˆ˜\˜Ú[›ÝX›ÛÚËY\Ø\X\š[™ËXØ\ÙK^ßH‹ˆ]ZYŽ›™]×Ý

Bˆ
JNÂˆ]ØÛX[\H[\Ü˜\žPØ\ÙQ\™XÝÜžJ\™XÝÜžK˜ÛÛ™J
JNÂˆÝŽ™œÎŽ˜Ü™X]WÙ\—Ø[
	™\™XÝÜžJK™^XÝ
˜Ü™X]H\Ø\X\š[™ËXØ\ÙH\™XÝÜžHŠNÂˆ]˜[š\ÚYÜ]H\™XÝÜžKš›Ú[Š˜[š\ÚY˜Ø\ÙKšœÛÛˆŠNÂˆÝŽ™œÎŽÜš]J	˜[š\ÚYÜ]ˆžßHŠK™^XÝ
Üš]HØ\ÙH]Ú[\Ø\X\ˆŠNÂˆ]˜[YÜ]H\™XÝÜžKš›Ú[Š˜[Y˜Ø\ÙKšœÛÛˆŠNÂˆÝŽ™œÎŽÜš]Jˆ	˜[YÜ]ˆ[˜ÛYWØž]\ÈJ‹‹‹Ùš^\™\ËØÚ\ØÛÜœ™XÝ™\ÜË˜Ø\ÙKšœÛÛˆŠKˆ
Bˆ™^XÝ
Üš]H™XÛÝ™\žHØ\ÙHŠNÂˆ]XÝ]™WÜ]H\™XÝÜžKš›Ú[Š˜XÝ]™K˜Ø\ÙKšœÛÛˆŠNÂˆ]Ø\ÙNˆØ\ÙQš[HBˆÙ\™WÚœÛÛŽŽ™œ›ÛWÜÝŠ[˜ÛYWÜÝˆJ‹‹‹Ùš^\™\ËØÚ\ØÛÜœ™XÝ™\ÜË˜Ø\ÙKšœÛÛˆŠJBˆ™^XÝ
˜ÛÜœ™XÝ™\ÜÈš^\™H\ÈH˜[YØ\ÙHŠNÂˆ]ÜšYÚ[˜[Ý]HHØ\ÙK]K˜ÛÛ™J
NÂˆ]]]\H\Ž˜]]ÛX][Û—ØÛÛ^
Ø\ÙK	˜XÝ]™WÜ]×ÜÝš[™×ÛÜÜÞJ
JNÂˆ]ÛÛ^HYÝZNŽÛÛ^Ž™Y˜][

NÂˆ]]]œ˜[YHHYœ˜[YNŽ‘œ˜[YNŽ—Û™]×ÚÚ]\Ý

NÂˆ]šY]ÜÜHYÝZNŽ™XÌŠLŒLŒ
NÂˆ]]][YHHŒÂ‚ˆ]ÛÛ˜\ˆH™[™\—ÚXY\Ü×Ø\Ùœ˜[YWØ]
ˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆ[YKˆ™XÎŽ›™]Ê
KˆšY]ÜÜˆ
NÂˆ]Ùš[HHÛXÚ×ÚXY\Ü×Ýš\ÚX›WÝ^Ø]
ˆ	˜ÛÛ^	›]]\	›]]œ˜[YK	›]][YK	ÛÛ˜\‹‘š[H‹šY]ÜÜˆ
NÂˆ]Y[HH™[™\—ÚXY\Ü×Ø\Ùœ˜[YWØ]
ˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆ[YKˆ™XÎŽ›™]Ê
KˆšY]ÜÜˆ
NÂˆ]ÛÜ[ˆHÛXÚ×ÚXY\Ü×Ýš\ÚX›WÝ^Ø]
ˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆ	›]][YKˆ	›Y[Kˆ“Ü[ˆØ\Ùx )ˆ‹ˆšY]ÜÜˆ
NÂˆØZ]Ù›Ü—ØØ\ÙWÛÜ[—Ù\™XÝÜžJ	›]]\	˜ÛÛ^
NÂˆ[YH
ÏHKŒÈŒŒÂˆ]XÚÙ\ˆH™[™\—ÚXY\Ü×Ø\Ùœ˜[YWØ]
ˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆ[YKˆ™XÎŽ›™]Ê
KˆšY]ÜÜˆ
NÂˆ]˜[š\ÚYHÛXÚ×ÚXY\Ü×Ýš\ÚX›WÝ^Ø]
ˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆ	›]][YKˆ	œXÚÙ\‹ˆ˜[š\ÚY˜Ø\ÙKšœÛÛˆ‹ˆšY]ÜÜˆ
NÂˆÝŽ™œÎŽœ™[[Ý™WÙš[J	˜[š\ÚYÜ]
K™^XÝ
œ™[[Ý™HÙ[XÝYØ\ÙH™Y›Ü™HÜ[š[™ÈŠNÂˆ]ÛÜ[—Ý˜[š\ÚYHÛXÚ×ÚXY\Ü×Ýš\ÚX›WÝ^Ø]
ˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆ	›]][YKˆ	˜[š\ÚYˆ“Ü[ˆÙ[XÝYØ\ÙH‹ˆšY]ÜÜˆ
NÂˆØZ]Ù›Ü—ØØ\ÙWÛØY
	›]]\	˜ÛÛ^
NÂˆ\ÜÙ\J\œÝ]\ËœÝ\×ÝÚ]
“ÐQRSQ0­ÈŠJNÂˆ\ÜÙ\J\œÝ]\Ë˜ÛÛZ[œÊ“›ÈÝXÚš[HŠH\œÝ]\Ë˜ÛÛZ[œÊ››Ý›Ý[™ŠJNÂˆ\ÜÙ\Ù\HJ\˜Ø\ÙK]KÜšYÚ[˜[Ý]JNÂˆ\ÜÙ\Ù\HJ\˜Ø\ÙWÜ]XÝ]™WÜ]×ÜÝš[™×ÛÜÜÞJ
JNÂ‚ˆ]ÛÛ˜\ˆH™[™\—ÚXY\Ü×Ø\Ùœ˜[YWØ]
ˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆ[YKˆ™XÎŽ›™]Ê
KˆšY]ÜÜˆ
NÂˆ]Ùš[HHÛXÚ×ÚXY\Ü×Ýš\ÚX›WÝ^Ø]
ˆ	˜ÛÛ^	›]]\	›]]œ˜[YK	›]][YK	ÛÛ˜\‹‘š[H‹šY]ÜÜˆ
NÂˆ]Y[HH™[™\—ÚXY\Ü×Ø\Ùœ˜[YWØ]
ˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆ[YKˆ™XÎŽ›™]Ê
KˆšY]ÜÜˆ
NÂˆ]ÛÜ[ˆHÛXÚ×ÚXY\Ü×Ýš\ÚX›WÝ^Ø]
ˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆ	›]][YKˆ	›Y[Kˆ“Ü[ˆØ\Ùx )ˆ‹ˆšY]ÜÜˆ
NÂˆØZ]Ù›Ü—ØØ\ÙWÛÜ[—Ù\™XÝÜžJ	›]]\	˜ÛÛ^
NÂˆ[YH
ÏHKŒÈŒŒÂˆ]XÚÙ\ˆH™[™\—ÚXY\Ü×Ø\Ùœ˜[YWØ]
ˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆ[YKˆ™XÎŽ›™]Ê
KˆšY]ÜÜˆ
NÂˆ\ÜÙ\Jš[™ÚXY\Ü×Ý^ÜÚ[
	œXÚÙ\‹˜[Y˜Ø\ÙKšœÛÛˆŠKš\×ÜÛÛYJ
JNÂˆ]˜[YHÛXÚ×ÚXY\Ü×Ýš\ÚX›WÝ^Ø]
ˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆ	›]][YKˆ	œXÚÙ\‹ˆ˜[Y˜Ø\ÙKšœÛÛˆ‹ˆšY]ÜÜˆ
NÂˆ]ÛÜ[—Ý˜[YHÛXÚ×ÚXY\Ü×Ýš\ÚX›WÝ^Ø]
ˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆ	›]][YKˆ	˜[Yˆ“Ü[ˆÙ[XÝYØ\ÙH‹ˆšY]ÜÜˆ
NÂˆØZ]Ù›Ü—ØØ\ÙWÛØY
	›]]\	˜ÛÛ^
NÂˆ\ÜÙ\Ù\HJ\œÝ]\ËÐTÑHÐQQŠNÂˆ\ÜÙ\Ù\HJ\˜Ø\ÙWÜ]˜[YÜ]×ÜÝš[™×ÛÜÜÞJ
JNÂˆ\ÜÙ\Ù\HJ\˜Ø\ÙK™[]Y\Ë›[Š
K
NÂˆB‚ˆÖÝ\ÝBˆ›ˆÜ[—ØØ\ÙWÛØY×Ø[™Ü™[™\œ×ÍL×Ù[]WÍL×Ü™[][ÛœÚ\ØØ\ÙJ
HÂˆ]]]Ø\ÙNˆØ\ÙQš[HBˆÙ\™WÚœÛÛŽŽ™œ›ÛWÜÝŠ[˜ÛYWÜÝˆJ‹‹‹Ùš^\™\ËØÚ\ØÛÜœ™XÝ™\ÜË˜Ø\ÙKšœÛÛˆŠJBˆ™^XÝ
˜ÛÜœ™XÝ™\ÜÈš^\™H\ÈH˜[YØ\ÙHŠNÂˆ][]WÝ[\]HHØ\ÙK™[]Y\ÖÌK˜ÛÛ™J
NÂˆ][š×Ý[\]HHØ\ÙK›[šÜÖÌK˜ÛÛ™J
NÂˆØ\ÙK]HH”Þ[]XÈš[HÜ[ˆÝ™\ÜÈ0­ÈLÈÈLÈ‹š[Ê
NÂˆØ\ÙK˜XÝ]™WØÚ\Ý]HHLÈ[]Y\È0­ÈLÈ™[][ÛœÚ\È‹š[Ê
NÂˆØ\ÙK™[]Y\ÈH
‹LÌ
Bˆ›X\
[™^[]HÂˆYˆ]ZYŽ™œ›ÛWÝLLŽ
WÌÌ
È[™^\ÈLLŽ
Kˆ˜[YNˆ›Ü›X]J‘š[HÜ[ˆPH[]HÚ[™^Œ_HŠKˆ]Z[ˆ”Þ[]XÈšXÝ[Û˜[š[K[Ü[ˆÝ™\ÜÈš^\™H‹š[Ê
Kˆ‹™[]WÝ[\]K˜ÛÛ™J
BˆJBˆ˜ÛÛXÝ

NÂˆØ\ÙK›[šÜÈH
‹LÌ
Bˆ›X\
[™^Âˆ]ÛÝ\˜ÙHH[™^	HØ\ÙK™[]Y\Ë›[Š
NÂˆ]ÝšYHHH
È
[™^ÈØ\ÙK™[]Y\Ë›[Š
JH
ˆMÎÂˆÝ\\ŽŽ“[šÈÂˆœ›ÛNˆØ\ÙK™[]Y\ÖÜÛÝ\˜ÙWKšYˆÎˆØ\ÙK™[]Y\ÖÊÛÝ\˜ÙH
ÈÝšYJH	HØ\ÙK™[]Y\Ë›[Š
WKšYˆÛÛ›™XÝ[Û—ÚYˆ›Ü›X]J‘’SKSÔS‹TPK^Ú[™^ŒŸHŠKˆ[™Ù\ÝÜÛÝ\˜ÙNˆÛÛYJœÞ[]XËYš[K[Ü[‹\XH‹š[Ê
JKˆ‹›[š×Ý[\]K˜ÛÛ™J
BˆBˆJBˆ˜ÛÛXÝ

NÂ‚ˆ]Ù\šX[^™YHÙ\™WÚœÛÛŽŽ×Ý™XÊ	˜Ø\ÙJK™^XÝ
œÝ™\ÜÈØ\ÙHÙ\šX[^™\ÈŠNÂˆ]š^\™WØž]\ÈHÙ\šX[^™Y›[Š
NÂˆ]š^\™WÜÚLMˆHÝ\\ŽŽœÚLM—Ú^
	œÙ\šX[^™Y
NÂˆ]Ø\ÙWÙ\™XÝÜžHBˆÝŽ™[ŽŽ[\Ù\Š
Kš›Ú[Š›Ü›X]J˜\˜Ú[›ÝX›ÛÚËYš[K[Ü[‹\Ý™\ÜË^ßH‹]ZYŽ›™]×Ý

JJNÂˆÝŽ™œÎŽ˜Ü™X]WÙ\—Ø[
	˜Ø\ÙWÙ\™XÝÜžJK™^XÝ
˜Ü™X]H\ÛÛ]YØ\ÙK[Ü[ˆ\™XÝÜžHŠNÂˆ]Ø\ÙWÜ]HØ\ÙWÙ\™XÝÜžKš›Ú[ŠœÝ™\ÜË˜Ø\ÙKšœÛÛˆŠNÂˆÝŽ™œÎŽÜš]J	˜Ø\ÙWÜ]	œÙ\šX[^™Y
K™^XÝ
Üš]HÞ[]XÈÝ™\ÜÈØ\ÙHŠNÂˆ›Ü
Ù\šX[^™Y
NÂˆ›Ü
Ø\ÙJNÂ‚ˆ][š]X[ØØ\ÙNˆØ\ÙQš[HBˆÙ\™WÚœÛÛŽŽ™œ›ÛWÜÝŠ[˜ÛYWÜÝˆJ‹‹‹Ùš^\™\ËØÚ\ØÛÜœ™XÝ™\ÜË˜Ø\ÙKšœÛÛˆŠJBˆ™^XÝ
˜ÛÜœ™XÝ™\ÜÈš^\™H™[XZ[œÈH˜[YØ\ÙHŠNÂˆ][š]X[Ý]HH[š]X[ØØ\ÙK]K˜ÛÛ™J
NÂˆ]]]\Bˆ\Ž˜]]ÛX][Û—ØÛÛ^
[š]X[ØØ\ÙK‹Ý\Ùš[K[Ü[‹\Ý™\ÜË\Ý\˜Ø\ÙKšœÛÛˆŠNÂˆ\˜Ø\ÙWÜ]Ú[œ]HØ\ÙWÜ]×ÜÝš[™×ÛÜÜÞJ
Kš[×ÛÝÛ™Y

NÂˆ]ÛÛ^HYÝZNŽÛÛ^Ž™Y˜][

NÂˆ]]]œ˜[YHHYœ˜[YNŽ‘œ˜[YNŽ—Û™]×ÚÚ]\Ý

NÂˆ]]][YHHŒÂˆ]ÛÛ˜\ˆH™[™\—ÚXY\Ü×Ø\Ùœ˜[YJ	˜ÛÛ^	›]]\	›]]œ˜[YK[YK™XÎŽ›™]Ê
JNÂˆ]Ùš[WÛY[HHÛXÚ×ÚXY\Ü×Ýš\ÚX›WÝ^
ˆ	˜ÛÛ^	›]]\	›]]œ˜[YK	›]][YK	ÛÛ˜\‹‘š[H‹ˆ
NÂˆ]Y[HH™[™\—ÚXY\Ü×Ø\Ùœ˜[YJ	˜ÛÛ^	›]]\	›]]œ˜[YK[YK™XÎŽ›™]Ê
JNÂˆ]ÜXÚÙ\—ÛY[HHÛXÚ×ÚXY\Ü×Ýš\ÚX›WÝ^
ˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆ	›]][YKˆ	›Y[Kˆ“Ü[ˆØ\Ùx )ˆ‹ˆ
NÂˆØZ]Ù›Ü—ØØ\ÙWÛÜ[—Ù\™XÝÜžJ	›]]\	˜ÛÛ^
NÂˆ[YH
ÏHKŒÈŒŒÂˆ]XÚÙ\ˆH™[™\—ÚXY\Ü×Ø\Ùœ˜[YJ	˜ÛÛ^	›]]\	›]]œ˜[YK[YK™XÎŽ›™]Ê
JNÂˆ\ÜÙ\Jš[™ÚXY\Ü×Ý^ÜÚ[
	œXÚÙ\‹œÝ™\ÜË˜Ø\ÙKšœÛÛˆŠKš\×ÜÛÛYJ
JNÂˆ]Ù[XÝYÙš[HHÛXÚ×ÚXY\Ü×Ýš\ÚX›WÝ^
ˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆ	›]][YKˆ	œXÚÙ\‹ˆœÝ™\ÜË˜Ø\ÙKšœÛÛˆ‹ˆ
NÂˆ]ØYÜÝ\YHÝŽ[YNŽ’[œÝ[Ž››ÝÊ
NÂˆ]ÛØYÜ™\]Y\ÝYHÛXÚ×ÚXY\Ü×Ýš\ÚX›WÝ^
ˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆ	›]][YKˆ	œÙ[XÝYÙš[Kˆ“Ü[ˆÙ[XÝYØ\ÙH‹ˆ
NÂˆ[YH
ÏHKŒÈŒŒÂˆ]ØY[™×Ùœ˜[YHBˆ™[™\—ÚXY\Ü×Ø\Ùœ˜[YJ	˜ÛÛ^	›]]\	›]]œ˜[YK[YK™XÎŽ›™]Ê
JNÂˆ]ØY[™×Ùœ˜[YWÛ\ÈHØYÜÝ\Y™[\ÙY

K˜\×ÛZ[\Ê
NÂˆ\ÜÙ\J\˜Ø\ÙWÛØYÝÛÜšÙ\‹š\×ÜÛÛYJ
JNÂˆ\ÜÙ\Ù\HJ\˜Ø\ÙK]K[š]X[Ý]JNÂˆ\ÜÙ\Jˆš[™ÚXY\Ü×Ý^ÜÚ[
	›ØY[™×Ùœ˜[YK“Ü[š[™ÈØ\ÙHŠKš\×ÜÛÛYJ
Kˆ›\™ÙHš[HØY[™ÈRH^ˆÎßH‹ˆÛÛXÝÚXY\Ü×Ý^Ê	›ØY[™×Ùœ˜[YJBˆ
NÂˆ\ÜÙ\JˆØY[™×Ùœ˜[YWÛ\ÈWÌˆ›ØY[™ÈRHœ˜[YHÛÚÈÛØY[™×Ùœ˜[YWÛ\ßH\È‚ˆ
NÂˆØZ]Ù›Ü—ØØ\ÙWÛØY
	›]]\	˜ÛÛ^
NÂˆ]ØYÙ[\ÙYÛ\ÈHØYÜÝ\Y™[\ÙY

K˜\×ÛZ[\Ê
NÂˆ\ÜÙ\Ù\HJ\œÝ]\ËÐTÑHÐQQŠNÂˆ\ÜÙ\Ù\HJ\˜Ø\ÙK™[]Y\Ë›[Š
KLÌ
NÂˆ\ÜÙ\Ù\HJ\˜Ø\ÙK›[šÜË›[Š
KLÌ
NÂˆ\ÜÙ\Ù\HJˆ\˜Ø\ÙK˜XÝ]™WØÚ\Ý]KˆLÈ[]Y\È0­ÈLÈ™[][ÛœÚ\È‚ˆ
NÂˆ\ÜÙ\Ù\HJ\˜Ø\ÙWÜ]Ø\ÙWÜ]×ÜÝš[™×ÛÜÜÞJ
JNÂ‚ˆ]œ˜[YWÜÝ\YHÝŽ[YNŽ’[œÝ[Ž››ÝÊ
NÂˆ[YH
ÏHKŒÈŒŒÂˆ]Ú\\ÈH™[™\—ÚXY\Ü×Ø\Ùœ˜[YJ	˜ÛÛ^	›]]\	›]]œ˜[YK[YK™XÎŽ›™]Ê
JNÂˆ]š\œÝÙœ˜[YWÙ[\ÙYÛ\ÈHœ˜[YWÜÝ\Y™[\ÙY

K˜\×ÛZ[\Ê
NÂˆ\ÜÙ\Jš[™ÚXY\Ü×Ý^ÜÚ[
	œÚ\\Ë‘š[HŠKš\×ÜÛÛYJ
JNÂˆš[ˆJˆ‘’SWÓÔS—ÔÕ‘TÔ×Ò”ÓÓˆž]\Ï^Ùš^\™WØž]\ßHÚLM^Ùš^\™WÜÚLMŸH[]Y\ÏML™[][ÛœÚ\ÏMLØYÛ\Ï^ÛØYÙ[\ÙYÛ\ßHØY[™×Ùœ˜[YWÛ\Ï^ÛØY[™×Ùœ˜[YWÛ\ßHš\œÝÛØYYÙœ˜[YWÛ\Ï^Ùš\œÝÙœ˜[YWÙ[\ÙYÛ\ßH‚ˆ
NÂˆ›Ü
\
NÂˆÝŽ™œÎŽœ™[[Ý™WÙ\—Ø[
	˜Ø\ÙWÙ\™XÝÜžJK™^XÝ
œ™[[Ý™HÞ[]XÈÝ™\ÜÈ\™XÝÜžHŠNÂˆB‚ˆÖÝ\ÝBˆ›ˆ]ZXÚ×ÛÜ[—ÛØY×Û˜[YYÜÜ[ÜÙX\˜ÚÝÚ]Ý]Ü[›š[™×Ú]

HÂˆ]]]Ø\ÙNˆØ\ÙQš[HBˆÙ\™WÚœÛÛŽŽ™œ›ÛWÜÝŠ[˜ÛYWÜÝˆJ‹‹‹Ùš^\™\ËØÚ\ØÛÜœ™XÝ™\ÜË˜Ø\ÙKšœÛÛˆŠJBˆ™^XÝ
˜ÛÜœ™XÝ™\ÜÈš^\™H\ÈH˜[YØ\ÙHŠNÂˆ]ÙX\˜ÚÚYH]ZYŽ™œ›ÛWÝLLŽ
ÌJNÂˆØ\ÙKœØ]™YÜÜ[ÜÙX\˜Ú\Ëœ\Ú
Ý\\ŽŽ”Ø]™YÜ[ÙX\˜ÚÂˆYˆÙX\˜ÚÚYˆ˜[YNˆÛÝ[\œ\HÛÚÝ\‹š[Ê
Kˆ]X˜\ÙWÜ]ˆ˜ÛÛXÝËœÜ[]H‹š[Ê
KˆÙ\šY\Îˆ˜ÛÛXÝ™]šY]È‹š[Ê
Kˆ]Y\žNˆ”ÑSPÕÛÝ\˜ÙK\™Ù]”“ÓHÛÛXÝÈÒT‘HÝ]\ÈHœÝ]\È‹š[Ê
Kˆ\˜[Y]\œÎˆ™XÈVÊœÝ]\È‹š[Ê
K^˜XÝ]™H‹š[Ê
JWKˆÙYYÜ\˜[Y]\—Û˜[YNˆ›Û™KˆJNÂˆ]]]\H\Ž˜]]ÛX][Û—ØÛÛ^
Ø\ÙK‹Ý\Ü]ZXÚË\Ü[\ÙX\˜Ú˜Ø\ÙKšœÛÛˆŠNÂˆ\œYÙHHÝ\\ŽŽ•ÛÜšÜÜXÙTYÙNŽÚ\Âˆ\˜ÛÛ[X[™Ü[]WÛÜ[ˆHYNÂˆ\ÜÙ\JÝ\\ŽŽœ]ZXÚ×ØÛÛ[X[™ÛX]Ú\ÊˆÛÝ[\œ\H‹ˆ”ÔSÙX\˜Ú0­ÈÛÝ[\œ\HÛÚÝ\‹ˆœØ]™Y]Y\žHÜ[]HÛÝ[\œ\HÛÚÝ\‚ˆ
JNÂ‚ˆ]ÛÛ^HYÝZNŽÛÛ^Ž™Y˜][

NÂˆ]]]œ˜[YHHYœ˜[YNŽ‘œ˜[YNŽ—Û™]×ÚÚ]\Ý

NÂˆ]]][YHHŒÂˆ]Ùš\œÝÜ[]HBˆ™[™\—ÚXY\Ü×Ø\Ùœ˜[YJ	˜ÛÛ^	›]]\	›]]œ˜[YK[YK™XÎŽ›™]Ê
JNÂˆ[YH
ÏHKŒÈŒŒÂˆ][]HH™[™\—ÚXY\Ü×Ø\Ùœ˜[YJ	˜ÛÛ^	›]]\	›]]œ˜[YK[YK™XÎŽ›™]Ê
JNÂˆ\ÜÙ\Jš[™ÚXY\Ü×Ý^ÜÚ[
	œ[]K‘ÓÈÈŠKš\×ÜÛÛYJ
JNÂˆ]ÛØYYHÛXÚ×ÚXY\Ü×Ýš\ÚX›WÝ^
ˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆ	›]][YKˆ	œ[]KˆÛÝ[\œ\HÛÚÝ\‹ˆ
NÂ‚ˆ\ÜÙ\JX\˜ÛÛ[X[™Ü[]WÛÜ[ŠNÂˆ\ÜÙ\JX]Ú\ÈJ\œYÙKÝ\\ŽŽ•ÛÜšÜÜXÙTYÙNŽ‘]JJNÂˆ\ÜÙ\JX]Ú\ÈJ\™]WÛ[ÙKÝ\\ŽŽ‘]S[ÙNŽ”Ü[™YÜ™\ÜÚ[ÛœÊJNÂˆ\ÜÙ\Ù\HJ\œÜ[ÜØ]™YÜÙX\˜ÚÚYÛÛYJÙX\˜ÚÚY
JNÂˆ\ÜÙ\Ù\HJ\œÜ[Ü]˜ÛÛXÝËœÜ[]HŠNÂˆ\ÜÙ\Ù\HJ\œÜ[ÜÙ\šY\Ë˜ÛÛXÝ™]šY]ÈŠNÂˆ\ÜÙ\Ù\HJˆ\œÜ[Ü]Y\žKˆ”ÑSPÕÛÝ\˜ÙK\™Ù]”“ÓHÛÛXÝÈÒT‘HÝ]\ÈHœÝ]\È‚ˆ
NÂˆ\ÜÙ\Ù\HJ\œÜ[Ü\˜[Y]\—Ý^œÝ]\Ï]^˜XÝ]™HŠNÂˆ\ÜÙ\J\˜Ø\ÙKœÛ˜\ÚÝËš\×Ù[\J
JNÂˆ\ÜÙ\J\œÜ[Ý˜[Y][Û—Ü™]šY]Ëš\×Û›Û™J
JNÂˆB‚ˆÖÝ\ÝBˆ›ˆ]ZXÚ×ÛÜ[—Ü™]šY]Ü×ÜÜ[ØØ\\™WÝÚ]Ý]Ü[›š[™×Ü]Y\žWÛÜ—Û]]][™×ØÚ\

HÂˆ]]]Ø\ÙNˆØ\ÙQš[HBˆÙ\™WÚœÛÛŽŽ™œ›ÛWÜÝŠ[˜ÛYWÜÝˆJ‹‹‹Ùš^\™\ËØÚ\ØÛÜœ™XÝ™\ÜË˜Ø\ÙKšœÛÛˆŠJBˆ™^XÝ
˜ÛÜœ™XÝ™\ÜÈš^\™H\œÙ\ÈŠNÂˆ]Ý\—ØÚ\ÚYH]ZYŽ™œ›ÛWÝLLŽ
LJNÂˆØ\ÙK˜Ú\ÝXœËœ\Ú
Ý\\ŽŽÚ\ØÝ[Y[ÂˆYˆÝ\—ØÚ\ÚYˆ]Nˆ’\ÝÜšXØ[ÔSÚ\‹š[Ê
Kˆ[]Y\ÎˆØ\ÙK™[]Y\Ë˜ÛÛ™J
Kˆ[šÜÎˆØ\ÙK›[šÜË˜ÛÛ™J
KˆX™[Îˆ™XÎŽ›™]Ê
Kˆ›ÛÛNˆÝ\\ŽŽ™Y˜][ØÚ\Þ›ÛÛJ
Kˆ[ŽˆÌŒŒKˆÛÛÜ™[˜]WØ›Ý[™Îˆ›Û™Kˆ[\]WÚYˆ›Û™KˆJNÂˆ]Ø\\™HHÝ\\ŽŽÛÛ›™XÝ[Û”Û˜\ÚÝÂˆYˆ]ZYŽ™œ›ÛWÝLLŽ
LŠKˆÚ\ÚYˆÛÛYJÝ\—ØÚ\ÚY
KˆÙ\šY\Îˆ›[ÛHÛÛXÝÈ‹š[Ê
KˆÛÝ\˜ÙWÚÙ^NˆœÜ[]N‹Ý\ØÛÛXÝËœÜ[]NŽ›[ÛHÛÛXÝÈ‹š[Ê
Kˆ]X˜\ÙWÜ]ˆ‹Ý\ØÛÛXÝËœÜ[]H‹š[Ê
KˆÛÛ™šYÝ\™YÙ]X˜\ÙWÜ]ˆ‹Ý\ØÛÛXÝËœÜ[]H‹š[Ê
Kˆ]Y\žNˆ”ÑSPÕÛÝ\˜ÙK\™Ù]”“ÓHÛÛXÝÈ‹š[Ê
Kˆ\˜[Y]\œÎˆ™XÎŽ›™]Ê
KˆØ\\™YØ]ˆŒŒ‹LLKLŽLŽŒŒˆ‹š[Ê
KˆÜ[]WÜØÚ[XWÝ™\œÚ[ÛŽˆ›Û™KˆÜ[]WÜØÚ[XWÙš[™Ù\œš[ˆ›Û™KˆÜ[]WÜØÚ[XWÛØš™XÝÎˆ›Û™KˆÛÛ›™XÝ[ÛœÎˆ™XÎŽ›™]Ê
KˆÚÚ\YÜ›ÝÜÎˆˆNÂˆØ\ÙKœÛ˜\ÚÝËœ\Ú
Ø\\™JNÂˆ]Û˜\ÚÝÚYHØ\ÙKœÛ˜\ÚÝÖÌKšYÂˆ]ÜšYÚ[˜[Ù[]Y\ÈHØ\ÙK™[]Y\Ë›[Š
NÂˆ]ÜšYÚ[˜[Û[šÜÈHØ\ÙK›[šÜË›[Š
NÂˆ]ÜšYÚ[˜[ÜÛ˜\ÚÝÈHØ\ÙKœÛ˜\ÚÝË›[Š
NÂˆ]]]\H\Ž˜]]ÛX][Û—ØÛÛ^
Ø\ÙK‹Ý\Ü]ZXÚË[Ü[‹\Ü[XØ\\™K˜Ø\ÙKšœÛÛˆŠNÂˆ\˜ÛÛ[X[™Ü[]WÛÜ[ˆHYNÂ‚ˆ]ÛÛ^HYÝZNŽÛÛ^Ž™Y˜][

NÂˆ]]]œ˜[YHHYœ˜[YNŽ‘œ˜[YNŽ—Û™]×ÚÚ]\Ý

NÂˆ]]][YHHŒÂˆ]Ùš\œÝH™[™\—ÚXY\Ü×Ø\Ùœ˜[YJ	˜ÛÛ^	›]]\	›]]œ˜[YK[YK™XÎŽ›™]Ê
JNÂˆ[YH
ÏHKŒÈŒŒÂˆ][]HH™[™\—ÚXY\Ü×Ø\Ùœ˜[YJ	˜ÛÛ^	›]]\	›]]œ˜[YK[YK™XÎŽ›™]Ê
JNÂˆ]ÛÛ[X[™H”™]šY]ÈÔSØ\\™H0­È[ÛHÛÛXÝÈ0­ÈŒ‹LLKLŽLŽŒŒˆŽÂˆ\ÜÙ\Jš[™ÚXY\Ü×Ý^ÜÚ[
	œ[]KÛÛ[X[™
Kš\×ÜÛÛYJ
JNÂˆ]ÜÙ[XÝYHÛXÚ×ÚXY\Ü×Ýš\ÚX›WÝ^
ˆ	˜ÛÛ^	›]]\	›]]œ˜[YK	›]][YK	œ[]KÛÛ[X[™ˆ
NÂ‚ˆ\ÜÙ\JX\˜ÛÛ[X[™Ü[]WÛÜ[ŠNÂˆ\ÜÙ\Ù\HJ\˜Ø\ÙK˜XÝ]™WØÚ\ÚYÝ\—ØÚ\ÚY
NÂˆ\ÜÙ\Ù\HJˆ\œÜ[ÜÛ˜\ÚÝÜÛÝ\˜ÙK˜\×Ù\™YŠ
KˆÛÛYJœÜ[]N‹Ý\ØÛÛXÝËœÜ[]NŽ›[ÛHÛÛXÝÈŠBˆ
NÂˆ\ÜÙ\Ù\HJ\œÜ[ÜÛ˜\ÚÝÚ[™^ÛÛYJ
JNÂˆ\ÜÙ\JX]Ú\ÈJ\™]WÛ[ÙKÝ\\ŽŽ‘]S[ÙNŽ”Ü[™YÜ™\ÜÚ[ÛœÊJNÂˆ\ÜÙ\JX]Ú\ÈJ\œYÙKÝ\\ŽŽ•ÛÜšÜÜXÙTYÙNŽ‘]JJNÂˆ\ÜÙ\Ù\HJ\˜Ø\ÙKœÛ˜\ÚÝË›[Š
KÜšYÚ[˜[ÜÛ˜\ÚÝÊNÂˆ\ÜÙ\Ù\HJ\˜Ø\ÙKœÛ˜\ÚÝÖÌKšYÛ˜\ÚÝÚY
NÂˆ\ÜÙ\Ù\HJ\˜Ø\ÙK™[]Y\Ë›[Š
KÜšYÚ[˜[Ù[]Y\ÊNÂˆ\ÜÙ\Ù\HJ\˜Ø\ÙK›[šÜË›[Š
KÜšYÚ[˜[Û[šÜÊNÂˆ\ÜÙ\J\œÜ[Ý˜[Y][Û—Ü™]šY]Ëš\×Û›Û™J
JNÂˆB‚ˆÖÝ\ÝBˆ›ˆ]ZXÚ×ÛÜ[—Ü™]šY]Ü×Ù˜Z[YØ]]ÛX][Û—Ü[—ØžWÙ^XÝÜ[—ÚY

HÂˆ]]]Ø\ÙNˆØ\ÙQš[HBˆÙ\™WÚœÛÛŽŽ™œ›ÛWÜÝŠ[˜ÛYWÜÝˆJ‹‹‹Ùš^\™\ËØÚ\ØÛÜœ™XÝ™\ÜË˜Ø\ÙKšœÛÛˆŠJBˆ™^XÝ
˜ÛÜœ™XÝ™\ÜÈš^\™H\œÙ\ÈŠNÂˆ][—ÚYH]ZYŽ™œ›ÛWÝLLŽ
ŒJNÂˆ]]][ŽˆÝ\\ŽŽ]]ÛX][Û”[ˆHÙ\™WÚœÛÛŽŽ™œ›ÛWÝ˜[YJÙ\™WÚœÛÛŽŽšœÛÛˆJÂˆšYŽˆ[—ÚYˆ˜˜]ÚÚYŽˆ]ZYŽ™œ›ÛWÝLLŽ
ŒŠKˆš›Ø—ÚYŽˆ]ZYŽ™œ›ÛWÝLLŽ
ŒÊKˆš›Ø—Û˜[YHŽˆ“[ÛHÛÛXÝÈ‹ˆ™]X˜\ÙWÜ]Žˆ‹Ý\ØÛÛXÝËœÜ[]H‹ˆœÙ\šY\ÈŽˆ›[ÛHÛÛXÝÈ‹ˆšYÙÙ\ˆŽˆœØÚY[Y‹ˆœÝ\YØ]ŽˆŒŒ‹LLKLŽLNNNŒˆ‹ˆ™š[š\ÚYØ]ŽˆŒŒ‹LLKLŽLŽŒŒˆ‹ˆœÝXØÙ\ÜÈŽˆ˜[ÙKˆ›Y\ÜØYÙHŽˆ››ÈÝXÚÛÛ[[ŽˆÝ]\È‚ˆJJBˆ™^XÝ
›Z[š[X[]]ÛX][Ûˆ[ˆ\œÙ\ÈÚ]Y˜][ÈŠNÂˆ[‹šYH[—ÚYÂˆØ\ÙK˜]]ÛX][Û—Ü[œËœ\Ú
[ŠNÂˆ]ÙXÛÛ™Ü[—ÚYH]ZYŽ™œ›ÛWÝLLŽ
Œ
NÂˆ]ÙXÛÛ™Ü[ŽˆÝ\\ŽŽ]]ÛX][Û”[ˆHÙ\™WÚœÛÛŽŽ™œ›ÛWÝ˜[YJÙ\™WÚœÛÛŽŽšœÛÛˆJÂˆšYŽˆÙXÛÛ™Ü[—ÚYˆš›Ø—ÚYŽˆ]ZYŽ™œ›ÛWÝLLŽ
ŒJKˆš›Ø—Û˜[YHŽˆ“[ÛHÛÛXÝÈ\˜Ú]™H‹ˆ™]X˜\ÙWÜ]Žˆ‹Ý\ØÛÛXÝËœÜ[]H‹ˆœÙ\šY\ÈŽˆ›[ÛHÛÛXÝÈ‹ˆšYÙÙ\ˆŽˆœØÚY[Y‹ˆœÝ\YØ]ŽˆŒŒ‹LLKLŽLNNŒˆ‹ˆ™š[š\ÚYØ]ŽˆŒŒ‹LLKLŽLNŒŒˆ‹ˆœÝXØÙ\ÜÈŽˆYKˆ›Y\ÜØYÙHŽˆ˜Ø\\™Y‚ˆJJBˆ™^XÝ
œÙXÛÛ™Z[š[X[]]ÛX][Ûˆ[ˆ\œÙ\ÈÚ]Y˜][ÈŠNÂˆØ\ÙK˜]]ÛX][Û—Ü[œËœ\Ú
ÙXÛÛ™Ü[ŠNÂˆ]]]\H\Ž˜]]ÛX][Û—ØÛÛ^
Ø\ÙK‹Ý\Ü]ZXÚË[Ü[‹X]]ÛX][Û‹\[‹˜Ø\ÙKšœÛÛˆŠNÂˆ\˜ÛÛ[X[™Ü[]WÛÜ[ˆHYNÂˆ\˜ÛÛ[X[™Ü[]WÜ]Y\žHH“[ÛHÛÛXÝÈ‹š[Ê
NÂˆ\˜]]ÛX][Û—Ü[—Ùš[\ˆH›ÛÙX\˜Ú‹š[Ê
NÂˆ\˜]]ÛX][Û—Ü[—ÝšYÙÙ\—Ùš[\ˆHœØÚY[Y‹š[Ê
NÂˆ\˜]]ÛX][Û—Ù˜Z[YÜ[œ×ÛÛ›HHYNÂˆ\˜]]ÛX][Û—ÜØÚ[XWØY\][Û—ÛÛ›HHYNÂˆ\˜]]ÛX][Û—ÜØÚ[XWÜÝXš[]WÛÛ›HHYNÂˆ\˜]]ÛX][Û—Ü[œ×Û™YY[™×Ü™]šY]ÈHYNÂˆ\˜]]ÛX][Û—Ü[œ×ÝÚ]Ý[œ™]šY]ÙYÜ™YÜ™\ÜÚ[ÛœÈHYNÂ‚ˆ]ÛÛ^HYÝZNŽÛÛ^Ž™Y˜][

NÂˆ]]]œ˜[YHHYœ˜[YNŽ‘œ˜[YNŽ—Û™]×ÚÚ]\Ý

NÂˆ]]][YHHŒÂˆ]Ùš\œÝH™[™\—ÚXY\Ü×Ø\Ùœ˜[YJ	˜ÛÛ^	›]]\	›]]œ˜[YK[YK™XÎŽ›™]Ê
JNÂˆ[YH
ÏHKŒÈŒŒÂˆ][]HH™[™\—ÚXY\Ü×Ø\Ùœ˜[YJ	˜ÛÛ^	›]]\	›]]œ˜[YK[YK™XÎŽ›™]Ê
JNÂˆ]š\œÝØÛÛ[X[™Bˆ”™]šY]ÈÔS[ˆ0­È[ÛHÛÛXÝÈ\˜Ú]™H0­ÈŒ‹LLKLŽLNŒŒˆ0­ÈTÔÈŽÂˆ]ÙXÛÛ™ØÛÛ[X[™H”™]šY]ÈÔS[ˆ0­È[ÛHÛÛXÝÈ0­ÈŒ‹LLKLŽLŽŒŒˆ0­ÈRSŽÂˆ\ÜÙ\Jš[™ÚXY\Ü×Ý^ÜÚ[
	œ[]Kš\œÝØÛÛ[X[™
Kš\×ÜÛÛYJ
JNÂˆ\ÜÙ\Jš[™ÚXY\Ü×Ý^ÜÚ[
	œ[]KÙXÛÛ™ØÛÛ[X[™
Kš\×ÜÛÛYJ
JNÂˆ[YH
ÏHKŒÈŒŒÂˆ]Û[Ý™YH™[™\—ÚXY\Ü×Ø\Ùœ˜[YJˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆ[YKˆ™XÈVÙYÝZNŽ‘]™[Ž’Ù^HÂˆÙ^NˆYÝZNŽ’Ù^NŽ\œ›ÝÑÝÛ‹ˆ\ÚXØ[ÚÙ^Nˆ›Û™Kˆ™\ÜÙYˆYKˆ™\X]ˆ˜[ÙKˆ[ÙYšY\œÎˆYÝZNŽ“[ÙYšY\œÎŽ™Y˜][

KˆWKˆ
NÂˆ[YH
ÏHKŒÈŒŒÂˆ]ØXÝ]˜]YH™[™\—ÚXY\Ü×Ø\Ùœ˜[YJˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆ[YKˆ™XÈVÙYÝZNŽ‘]™[Ž’Ù^HÂˆÙ^NˆYÝZNŽ’Ù^NŽ‘[\‹ˆ\ÚXØ[ÚÙ^Nˆ›Û™Kˆ™\ÜÙYˆYKˆ™\X]ˆ˜[ÙKˆ[ÙYšY\œÎˆYÝZNŽ“[ÙYšY\œÎŽ™Y˜][

KˆWKˆ
NÂ‚ˆ\ÜÙ\JX\˜ÛÛ[X[™Ü[]WÛÜ[ŠNÂˆ\ÜÙ\JX]Ú\ÈJ\œYÙKÝ\\ŽŽ•ÛÜšÜÜXÙTYÙNŽ‘]JJNÂˆ\ÜÙ\JX]Ú\ÈJ\™]WÛ[ÙKÝ\\ŽŽ‘]S[ÙNŽ]]ÛX][ÛŠJNÂˆ\ÜÙ\Ù\HJ\˜]]ÛX][Û—Ü[—Ùš[\‹[—ÚY×ÜÝš[™Ê
JNÂˆ\ÜÙ\Ù\HJ\˜]]ÛX][Û—Ü[—ÝšYÙÙ\—Ùš[\‹˜[ŠNÂˆ\ÜÙ\JX\˜]]ÛX][Û—Ù˜Z[YÜ[œ×ÛÛ›JNÂˆ\ÜÙ\JX\˜]]ÛX][Û—ÜØÚ[XWØY\][Û—ÛÛ›JNÂˆ\ÜÙ\JX\˜]]ÛX][Û—ÜØÚ[XWÜÝXš[]WÛÛ›JNÂˆ\ÜÙ\JX\˜]]ÛX][Û—Ü[œ×Û™YY[™×Ü™]šY]ÊNÂˆ\ÜÙ\JX\˜]]ÛX][Û—Ü[œ×ÝÚ]Ý[œ™]šY]ÙYÜ™YÜ™\ÜÚ[ÛœÊNÂˆ\ÜÙ\Ù\HJ\˜Ø\ÙK˜]]ÛX][Û—Ü[œÖÌKšY[—ÚY
NÂˆ\ÜÙ\J\˜Ø\ÙKœÛ˜\ÚÝËš\×Ù[\J
JNÂˆB‚ˆÖÝ\ÝBˆ›ˆ]ZXÚ×ÛÜ[—ÛÜ[œ×Û˜[YYØÚ\ÝX—ØžWÝ]J
HÂˆ]]]Ø\ÙNˆØ\ÙQš[HBˆÙ\™WÚœÛÛŽŽ™œ›ÛWÜÝŠ[˜ÛYWÜÝˆJ‹‹‹Ùš^\™\ËØÚ\ØÛÜœ™XÝ™\ÜË˜Ø\ÙKšœÛÛˆŠJBˆ™^XÝ
˜ÛÜœ™XÝ™\ÜÈš^\™H\œÙ\ÈŠNÂˆ]\™Ù]ØÚ\ÚYH]ZYŽ™œ›ÛWÝLLŽ
ÌJNÂˆØ\ÙK˜Ú\ÝXœËœ\Ú
Ý\\ŽŽÚ\ØÝ[Y[ÂˆYˆ\™Ù]ØÚ\ÚYˆ]Nˆ’\˜›ÜˆYÚ0­ÈÛÝ[\œ\Y\È‹š[Ê
Kˆ›ÛÛNˆÝ\\ŽŽ™Y˜][ØÚ\Þ›ÛÛJ
Kˆ[ŽˆÌŒŒKˆÛÛÜ™[˜]WØ›Ý[™Îˆ›Û™Kˆ[]Y\ÎˆØ\ÙK™[]Y\Ë˜ÛÛ™J
Kˆ[šÜÎˆØ\ÙK›[šÜË˜ÛÛ™J
KˆX™[Îˆ™XÎŽ›™]Ê
Kˆ[\]WÚYˆ›Û™KˆJNÂˆ]\™Ù]Ý]HHØ\ÙK˜Ú\ÝXœÖÌK]K˜ÛÛ™J
NÂˆ]]]\H\Ž˜]]ÛX][Û—ØÛÛ^
Ø\ÙK‹Ý\Ü]ZXÚË[Ü[‹XÚ\]X‹˜Ø\ÙKšœÛÛˆŠNÂˆ\œYÙHHÝ\\ŽŽ•ÛÜšÜÜXÙTYÙNŽ‘]NÂˆ\˜ÛÛ[X[™Ü[]WÛÜ[ˆHYNÂˆ\˜ÛÛ[X[™Ü[]WÜ]Y\žHH’\˜›ÜˆYÚ‹š[Ê
NÂ‚ˆ]ÛÛ^HYÝZNŽÛÛ^Ž™Y˜][

NÂˆ]]]œ˜[YHHYœ˜[YNŽ‘œ˜[YNŽ—Û™]×ÚÚ]\Ý

NÂˆ]]][YHHŒÂˆ]Ùš\œÝH™[™\—ÚXY\Ü×Ø\Ùœ˜[YJ	˜ÛÛ^	›]]\	›]]œ˜[YK[YK™XÎŽ›™]Ê
JNÂˆ[YH
ÏHKŒÈŒŒÂˆ][]HH™[™\—ÚXY\Ü×Ø\Ùœ˜[YJ	˜ÛÛ^	›]]\	›]]œ˜[YK[YK™XÎŽ›™]Ê
JNÂˆ]ÛÛ[X[™H›Ü›X]JÚ\0­ÈÝ\™Ù]Ý]_HŠNÂˆ\ÜÙ\Jš[™ÚXY\Ü×Ý^ÜÚ[
	œ[]K	˜ÛÛ[X[™
Kš\×ÜÛÛYJ
JNÂˆ]ÜÙ[XÝYHÛXÚ×ÚXY\Ü×Ýš\ÚX›WÝ^
ˆ	˜ÛÛ^	›]]\	›]]œ˜[YK	›]][YK	œ[]K	˜ÛÛ[X[™ˆ
NÂ‚ˆ\ÜÙ\Ù\HJ\˜Ø\ÙK˜XÝ]™WØÚ\ÚY\™Ù]ØÚ\ÚY
NÂˆ\ÜÙ\Ù\HJ\˜Ø\ÙK˜XÝ]™WØÚ\Ý]K\™Ù]Ý]JNÂˆ\ÜÙ\JX]Ú\ÈJ\œYÙKÝ\\ŽŽ•ÛÜšÜÜXÙTYÙNŽÚ\
JNÂˆ\ÜÙ\JX\œÚÝ×Ý[Y[[™JNÂˆB‚ˆÖÝ\ÝBˆ›ˆ]ZXÚ×ÛÜ[—Ü™Z[œÜXÝ×ÜØ]™YÚ[\ÜÙ\ÚYÛ—ÝÚ]Ý]Ú[\Ü[™×ØÚ\Ù]J
HÂˆ]›ÛÝHÝŽ™[ŽŽ[\Ù\Š
Kš›Ú[Š›Ü›X]Jˆ˜\˜Ú[›ÝX›ÛÚË\]ZXÚËZ[\ÜY\ÚYÛ‹^ßH‹ˆ]ZYŽ›™]×Ý

Bˆ
JNÂˆÝŽ™œÎŽ˜Ü™X]WÙ\—Ø[
	œ›ÛÝ
K™^XÝ
˜Ü™X]H]ZXÚÈÜ[ˆ[\Üš^\™H\™XÝÜžHŠNÂˆ]ÛÝ\˜ÙWÜ]H›ÛÝš›Ú[Š˜ÛÛXÝË˜ÜÝˆŠNÂˆÝŽ™œÎŽÜš]J	œÛÝ\˜ÙWÜ]™œ›ÛWÛ˜[YK×Û˜[YW[K™]WˆŠBˆ™^XÝ
Üš]H]ZXÚÈÜ[ˆ[\Üš^\™HŠNÂˆ]]]Ø\ÙNˆØ\ÙQš[HBˆÙ\™WÚœÛÛŽŽ™œ›ÛWÜÝŠ[˜ÛYWÜÝˆJ‹‹‹Ùš^\™\ËØÚ\ØÛÜœ™XÝ™\ÜË˜Ø\ÙKšœÛÛˆŠJBˆ™^XÝ
˜ÛÜœ™XÝ™\ÜÈš^\™H\œÙ\ÈŠNÂˆ]\ÚYÛ—ÚYH]ZYŽ™œ›ÛWÝLLŽ
ÌŠNÂˆØ\ÙKš[\ÜÜÜXÚYšXØ][ÛœËœ\Ú
Ý\\ŽŽ’[\ÜÜXÚYšXØ][ÛˆÂˆYˆ\ÚYÛ—ÚYˆ˜[YNˆÛÛXÝÈ™YY‹š[Ê
KˆX\[™ÎˆÝ\\ŽŽ’[\ÜÛÛ[[“X\[™ÈÂˆÛÝ\˜ÙNˆ™œ›ÛWÛ˜[YH‹š[Ê
Kˆ\™Ù]ˆ×Û˜[YH‹š[Ê
Kˆ‹‘Y˜][Ž™Y˜][

BˆKˆXY\—ÜÚYÛ˜]\™Nˆ™XÈVÈ™œ›ÛWÛ˜[YH‹š[Ê
K×Û˜[YH‹š[Ê
WKˆ\ÝÜÛÝ\˜ÙWÜ]ˆÛÛYJÛÝ\˜ÙWÜ]×ÜÝš[™×ÛÜÜÞJ
Kš[×ÛÝÛ™Y

JKˆJNÂˆ]ÜšYÚ[˜[Ù[]Y\ÈHØ\ÙK™[]Y\Ë›[Š
NÂˆ]ÜšYÚ[˜[Û[šÜÈHØ\ÙK›[šÜË›[Š
NÂˆ]Ø\ÙWÜ]H›ÛÝš›Ú[Š˜Ø\ÙKšœÛÛˆŠNÂˆ]]]\H\Ž˜]]ÛX][Û—ØÛÛ^
Ø\ÙK	˜Ø\ÙWÜ]×ÜÝš[™×ÛÜÜÞJ
JNÂˆ\˜ÛÛ[X[™Ü[]WÛÜ[ˆHYNÂ‚ˆ]ÛÛ^HYÝZNŽÛÛ^Ž™Y˜][

NÂˆ]]]œ˜[YHHYœ˜[YNŽ‘œ˜[YNŽ—Û™]×ÚÚ]\Ý

NÂˆ]]][YHHŒÂˆ]Ùš\œÝH™[™\—ÚXY\Ü×Ø\Ùœ˜[YJ	˜ÛÛ^	›]]\	›]]œ˜[YK[YK™XÎŽ›™]Ê
JNÂˆ[YH
ÏHKŒÈŒŒÂˆ][]HH™[™\—ÚXY\Ü×Ø\Ùœ˜[YJ	˜ÛÛ^	›]]\	›]]œ˜[YK[YK™XÎŽ›™]Ê
JNÂˆ\ÜÙ\Jš[™ÚXY\Ü×Ý^ÜÚ[
	œ[]K”™Z[œÜXÝ[\Ü0­ÈÛÛXÝÈ™YYŠKš\×ÜÛÛYJ
JNÂˆ]ÜÙ[XÝYHÛXÚ×ÚXY\Ü×Ýš\ÚX›WÝ^
ˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆ	›]][YKˆ	œ[]Kˆ”™Z[œÜXÝ[\Ü0­ÈÛÛXÝÈ™YY‹ˆ
NÂ‚ˆ\ÜÙ\JX\˜ÛÛ[X[™Ü[]WÛÜ[ŠNÂˆ\ÜÙ\JX]Ú\ÈJ\œYÙKÝ\\ŽŽ•ÛÜšÜÜXÙTYÙNŽÚ\
JNÂˆ\ÜÙ\Ù\HJ\š[\ÜÜ]ÛÝ\˜ÙWÜ]×ÜÝš[™×ÛÜÜÞJ
JNÂˆ\ÜÙ\J\š[\ÜÚ[œÜXÝ[Û—ÝÛÜšÙ\‹š\×ÜÛÛYJ
JNÂˆ\ÜÙ\JX\œÚÝ×Ú[\ÜÝÚ^˜\™
NÂˆ\ÜÙ\Ù\HJ\˜Ø\ÙK™[]Y\Ë›[Š
KÜšYÚ[˜[Ù[]Y\ÊNÂˆ\ÜÙ\Ù\HJ\˜Ø\ÙK›[šÜË›[Š
KÜšYÚ[˜[Û[šÜÊNÂ‚ˆ][œÜXÝ[ÛˆH\ˆš[\ÜÚ[œÜXÝ[Û—ÝÛÜšÙ\‚ˆZÙJ
Bˆ™^XÝ
”]ZXÚÈÜ[ˆÝ\È˜XÚÙÜ›Ý[™[œÜXÝ[ÛˆŠBˆœ™XÝ—Ý[Y[Ý]
ÝŽ[YNŽ‘\˜][ÛŽŽ™œ›ÛWÜÙXÜÊJJBˆ™^XÝ
˜˜XÚÙÜ›Ý[™[œÜXÝ[ÛˆÛÛ\]\ÈŠBˆ™^XÝ
ÔÕˆÛÝ\˜ÙH™[XZ[œÈ˜[YŠNÂˆ\˜\WÙ[[Z]YÚ[\ÜÚ[œÜXÝ[ÛŠ[œÜXÝ[ÛŠNÂˆ\ÜÙ\J\œÚÝ×Ú[\ÜÝÚ^˜\™
NÂˆ\ÜÙ\Ù\HJ\œÙ[XÝYÚ[\ÜÜÜXËÛÛYJ\ÚYÛ—ÚY
JNÂˆ\ÜÙ\Ù\HJ\š[\ÜØÛÛ[[—ÛX\[™ËœÛÝ\˜ÙK™œ›ÛWÛ˜[YHŠNÂˆ\ÜÙ\Ù\HJ\š[\ÜØÛÛ[[—ÛX\[™Ë\™Ù]×Û˜[YHŠNÂˆ\ÜÙ\Ù\HJ\˜Ø\ÙK™[]Y\Ë›[Š
KÜšYÚ[˜[Ù[]Y\ÊNÂˆ\ÜÙ\Ù\HJ\˜Ø\ÙK›[šÜË›[Š
KÜšYÚ[˜[Û[šÜÊNÂˆÝŽ™œÎŽœ™[[Ý™WÙ\—Ø[
›ÛÝ
K™^XÝ
œ™[[Ý™H]ZXÚÈÜ[ˆ[\Üš^\™H\™XÝÜžHŠNÂˆB‚ˆÖÝ\ÝBˆ›ˆ™Z[œÜXÝÜØ]™YÚ[\ÜÙ\ÚYÛ—ÙÙ\×Û›ÝØÚ[™ÙWÜÝ]WÝÚ[WÚ[\ÜÚ\×Ø\ÞJ
HÂˆ]›ÛÝHÝŽ™[ŽŽ[\Ù\Š
Kš›Ú[Š›Ü›X]Jˆ˜\˜Ú[›ÝX›ÛÚËX\ÞKZ[\ÜY\ÚYÛ‹^ßH‹ˆ]ZYŽ›™]×Ý

Bˆ
JNÂˆÝŽ™œÎŽ˜Ü™X]WÙ\—Ø[
	œ›ÛÝ
K™^XÝ
˜Ü™X]H\ÞH[\Üš^\™H\™XÝÜžHŠNÂˆ]ÛÝ\˜ÙWÜ]H›ÛÝš›Ú[Š˜ÛÛXÝË˜ÜÝˆŠNÂˆÝŽ™œÎŽÜš]J	œÛÝ\˜ÙWÜ]™œ›ÛWÛ˜[YK×Û˜[YW[K™]WˆŠBˆ™^XÝ
Üš]H\ÞH[\Üš^\™HŠNÂˆ]]]Ø\ÙNˆØ\ÙQš[HBˆÙ\™WÚœÛÛŽŽ™œ›ÛWÜÝŠ[˜ÛYWÜÝˆJ‹‹‹Ùš^\™\ËØÚ\ØÛÜœ™XÝ™\ÜË˜Ø\ÙKšœÛÛˆŠJBˆ™^XÝ
˜ÛÜœ™XÝ™\ÜÈš^\™H\œÙ\ÈŠNÂˆ]\ÚYÛ—ÚYH]ZYŽ™œ›ÛWÝLLŽ
ÌÊNÂˆØ\ÙKš[\ÜÜÜXÚYšXØ][ÛœËœ\Ú
Ý\\ŽŽ’[\ÜÜXÚYšXØ][ÛˆÂˆYˆ\ÚYÛ—ÚYˆ˜[YNˆÛÛXÝÈ™YY‹š[Ê
KˆX\[™ÎˆÝ\\ŽŽ’[\ÜÛÛ[[“X\[™ÈÂˆÛÝ\˜ÙNˆ™œ›ÛWÛ˜[YH‹š[Ê
Kˆ\™Ù]ˆ×Û˜[YH‹š[Ê
Kˆ‹‘Y˜][Ž™Y˜][

BˆKˆXY\—ÜÚYÛ˜]\™Nˆ™XÈVÈ™œ›ÛWÛ˜[YH‹š[Ê
K×Û˜[YH‹š[Ê
WKˆ\ÝÜÛÝ\˜ÙWÜ]ˆÛÛYJÛÝ\˜ÙWÜ]×ÜÝš[™×ÛÜÜÞJ
Kš[×ÛÝÛ™Y

JKˆJNÂˆ]]]\H\Ž˜]]ÛX][Û—ØÛÛ^
Ø\ÙK	œ›ÛÝš›Ú[Š˜Ø\ÙKšœÛÛˆŠK×ÜÝš[™×ÛÜÜÞJ
JNÂˆ]ÜšYÚ[˜[Ü]H˜Ý\œ™[KZ[œÜXÝY˜ÜÝˆŽÂˆ\š[\ÜÜ]HÜšYÚ[˜[Ü]š[Ê
NÂˆ\œ[™[™×Ú[\ÜÙ\ÚYÛ—ÜÛÝ\˜ÙHHÛÛYJ]ZYŽ™œ›ÛWÝLLŽ
Ì
JNÂˆ]
ÜÙ[™\‹™XÙZ]™\ŠHHÝŽœÞ[˜ÎŽ›\ØÎŽ˜Ú[›™[

NÂˆ\š[\ÜÚ[œÜXÝ[Û—ÝÛÜšÙ\ˆHÛÛYJ™XÙZ]™\ŠNÂ‚ˆ\œ™Z[œÜXÝÚ[\ÜÙ\ÚYÛ—Û\ÝÜÛÝ\˜ÙJ\ÚYÛ—ÚY
NÂ‚ˆ\ÜÙ\Ù\HJ\š[\ÜÜ]ÜšYÚ[˜[Ü]
NÂˆ\ÜÙ\Ù\HJˆ\œ[™[™×Ú[\ÜÙ\ÚYÛ—ÜÛÝ\˜ÙKˆÛÛYJ]ZYŽ™œ›ÛWÝLLŽ
Ì
JBˆ
NÂˆ\ÜÙ\J\š[\ÜÚ[œÜXÝ[Û—ÝÛÜšÙ\‹š\×ÜÛÛYJ
JNÂˆ\ÜÙ\J\œÝ]\Ë˜ÛÛZ[œÊ’STÔ••TÖHŠJNÂˆ›Ü
\
NÂˆÝŽ™œÎŽœ™[[Ý™WÙ\—Ø[
›ÛÝ
K™^XÝ
œ™[[Ý™H\ÞH[\Üš^\™H\™XÝÜžHŠNÂˆB‚ˆÖÝ\ÝBˆ›ˆ]ZXÚ×ÛÜ[—Ù[\—ÝÚ]Ý]ØWÜ]Y\žWÚÙY\×ØÚ\Ø\×ÝWÙY˜][

HÂˆ]Ø\ÙNˆØ\ÙQš[HBˆÙ\™WÚœÛÛŽŽ™œ›ÛWÜÝŠ[˜ÛYWÜÝˆJ‹‹‹Ùš^\™\ËØÚ\ØÛÜœ™XÝ™\ÜË˜Ø\ÙKšœÛÛˆŠJBˆ™^XÝ
˜ÛÜœ™XÝ™\ÜÈš^\™H\ÈH˜[YØ\ÙHŠNÂˆ]]]\H\Ž˜]]ÛX][Û—ØÛÛ^
Ø\ÙK‹Ý\Ü]ZXÚË[Ü[‹YY˜][˜Ø\ÙKšœÛÛˆŠNÂˆ\œYÙHHÝ\\ŽŽ•ÛÜšÜÜXÙTYÙNŽ‘]NÂˆ\˜ÛÛ[X[™Ü[]WÛÜ[ˆHYNÂ‚ˆ]ÛÛ^HYÝZNŽÛÛ^Ž™Y˜][

NÂˆ]]]œ˜[YHHYœ˜[YNŽ‘œ˜[YNŽ—Û™]×ÚÚ]\Ý

NÂˆ]ÈHÛÛ^œ[ŠˆYÝZNŽ”˜]Ò[œ]ÂˆØÜ™Y[—Ü™XÝˆÛÛYJYÝZNŽ”™XÝŽ™œ›ÛWÛZ[—ÜÚ^™JˆYÝZNŽ”ÜÌŽŽ–‘T“ËˆYÝZNŽ™XÌŠMŒLŒ
Kˆ
JKˆ[YNˆÛÛYJŒ
Kˆ]™[Îˆ™XÈVÙYÝZNŽ‘]™[Ž’Ù^HÂˆÙ^NˆYÝZNŽ’Ù^NŽ‘[\‹ˆ\ÚXØ[ÚÙ^Nˆ›Û™Kˆ™\ÜÙYˆYKˆ™\X]ˆ˜[ÙKˆ[ÙYšY\œÎˆYÝZNŽ“[ÙYšY\œÎŽ™Y˜][

KˆWKˆ‹‘Y˜][Ž™Y˜][

BˆKˆÛÛ^Yœ˜[YNŽ\Ž\]J	›]]\ÛÛ^	›]]œ˜[YJKˆ
NÂ‚ˆ\ÜÙ\JX]Ú\ÈJ\œYÙKÝ\\ŽŽ•ÛÜšÜÜXÙTYÙNŽÚ\
JNÂˆ\ÜÙ\JX\˜ÛÛ[X[™Ü[]WÛÜ[ŠNÂˆ\ÜÙ\J\œ[™[™×ØØ\ÙWØXÝ[Û‹š\×Û›Û™J
JNÂˆB‚ˆÖÝ\ÝBˆ›ˆ]]ÛX][Û—ÝÛÜšÜÜXÙWÚY\×Ù\XØ]WÛ˜]šYØ][Û—Ø[™Ùš[WÙ^Ú[™ÙWÙšY[Ê
HÂˆ]]]Ø\ÙNˆØ\ÙQš[HBˆÙ\™WÚœÛÛŽŽ™œ›ÛWÜÝŠ[˜ÛYWÜÝˆJ‹‹‹Ùš^\™\ËØÚ\ØÛÜœ™XÝ™\ÜË˜Ø\ÙKšœÛÛˆŠJBˆ™^XÝ
˜ÛÜœ™XÝ™\ÜÈš^\™H\ÈH˜[YØ\ÙHŠNÂˆØ\ÙK™\ØÜš\[ÛˆH”™]Z[™YØ\ÙH\ØÜš\[Ûˆ‹š[Ê
NÂˆ]]]\H\Ž˜]]ÛX][Û—ØÛÛ^
Ø\ÙK‹Ý\Ø]]ÛX][Û‹]ÛÜšÜÜXÙK]ZK˜Ø\ÙKšœÛÛˆŠNÂˆ][ØØ\ÙWÜ]H\˜Ø\ÙWÜ]Ú[œ]˜ÛÛ™J
NÂˆ\œYÙHHÝ\\ŽŽ•ÛÜšÜÜXÙTYÙNŽ‘]NÂˆ\™]WÛ[ÙHHÝ\\ŽŽ‘]S[ÙNŽ]]ÛX][ÛŽÂˆ\š[\ÜÜ]HœØ[\K˜ÜÝˆ‹š[Ê
NÂˆ\™^ÜÜ]H˜Ú\˜ÜÝˆ‹š[Ê
NÂ‚ˆ]ÛÛ^HYÝZNŽÛÛ^Ž™Y˜][

NÂˆ]]]œ˜[YHHYœ˜[YNŽ‘œ˜[YNŽ—Û™]×ÚÚ]\Ý

NÂˆ]]]ÛX][Û—ÝZHBˆ™[™\—ÚXY\Ü×Ø\Ùœ˜[YJ	˜ÛÛ^	›]]\	›]]œ˜[YKŒ™XÎŽ›™]Ê
JNÂˆ›Üˆš\ÚX›H[ˆÂˆUUÓPUSÓˆ‹ˆØ\ÙHš[H‹ˆ”ÔSUUÓPUSÓˆ‹ˆ”‘TPUP“HÔSS‘ÑTÕSÓˆ“Ð”È‹ˆHÂˆ\ÜÙ\Jˆš[™ÚXY\Ü×Ý^ÜÚ[
	˜]]ÛX][Û—ÝZKš\ÚX›JKš\×ÜÛÛYJ
Kˆ™^XÝYš\ÚX›H]]ÛX][ÛˆÛÜšÜÜXÙHÛÛ›ÛˆÝš\ÚX›_H‚ˆ
NÂˆBˆ]]Ü™XÝBˆš[™ÚXY\Ü×Ý^Ü™XÝ
	˜]]ÛX][Û—ÝZK‹Ý\Ø]]ÛX][Û‹]ÛÜšÜÜXÙK]ZK˜Ø\ÙKšœÛÛˆŠBˆ™^XÝ
˜Ø\ÙHš[H]™[XZ[œÈš\ÚX›H[ˆH]]ÛX][ÛˆÛÜšÜÜXÙHŠNÂˆ]ÛÛ\Ùœ˜[YHH™[™\—ÚXY\Ü×Ø\Ùœ˜[YJˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆKŒÈŒŒˆ™XÈVÙYÝZNŽ‘]™[Ž”Ú[\“[Ý™Y
]Ü™XÝ˜Ù[\Š
JWKˆ
NÂˆ\ÜÙ\Jˆš[™ÚXY\Ü×Ý^ÜÚ[
	ÛÛ\Ùœ˜[YK	™[ØØ\ÙWÜ]
Kš\×ÜÛÛYJ
KˆšÝ™\š[™ÈHØ\ÙH]ÚÝ[ÚÝÈ]È[ÛÛ\‚ˆ
NÂˆ›ÜˆY[ˆ[ˆÈÐTÑH‘PÓÔ‘È‹‘\ØÜš\[Ûˆ‹’[\Ü]‹‘^Ü]—HÂˆ\ÜÙ\Jˆš[™ÚXY\Ü×Ý^ÜÚ[
	˜]]ÛX][Û—ÝZKY[ŠKš\×Û›Û™J
Kˆš\œ™[]˜[ÛÛ›ÛÚÝ[™HY[ˆ[ˆ]]ÛX][ÛŽˆÚY[ŸH‚ˆ
NÂˆB‚ˆ\™]WÛ[ÙHHÝ\\ŽŽ‘]S[ÙNŽ”™[][ÛœÚ\ÎÂˆ]ÛÛ›™XÝ[Ûœ×ÝZHBˆ™[™\—ÚXY\Ü×Ø\Ùœ˜[YJ	˜ÛÛ^	›]]\	›]]œ˜[YKKŒÈŒŒ™XÎŽ›™]Ê
JNÂˆ›Üˆš\ÚX›H[ˆÈÐTÑH‘PÓÔ‘È‹‘\ØÜš\[Ûˆ‹’[\Ü]‹‘^Ü]—HÂˆ\ÜÙ\Jˆš[™ÚXY\Ü×Ý^ÜÚ[
	˜ÛÛ›™XÝ[Ûœ×ÝZKš\ÚX›JKš\×ÜÛÛYJ
KˆÛÛ›™XÝ[ÛœÈÛÜšÜÜXÙHÚÝ[™]Z[ˆ]ÈØ\ÙH[™[\˜Ú[™ÙHÛÛ›ÛˆÝš\ÚX›_H‚ˆ
NÂˆBˆ\ÜÙ\Jš[™ÚXY\Ü×Ý^ÜÚ[
	˜ÛÛ›™XÝ[Ûœ×ÝZK”™]Z[™YØ\ÙH\ØÜš\[ÛˆŠKš\×ÜÛÛYJ
JNÂˆ\ÜÙ\Jš[™ÚXY\Ü×Ý^ÜÚ[
	˜ÛÛ›™XÝ[Ûœ×ÝZKœØ[\K˜ÜÝˆŠKš\×ÜÛÛYJ
JNÂˆ\ÜÙ\Jš[™ÚXY\Ü×Ý^ÜÚ[
	˜ÛÛ›™XÝ[Ûœ×ÝZK˜Ú\˜ÜÝˆŠKš\×ÜÛÛYJ
JNÂˆ\ÜÙ\Ù\HJ\š[\ÜÜ]œØ[\K˜ÜÝˆŠNÂˆ\ÜÙ\Ù\HJ\™^ÜÜ]˜Ú\˜ÜÝˆŠNÂˆB‚ˆÖÝ\ÝBˆ›ˆ[š×Ü™XÛÜ™ÝX›WÝš\X[^™\×Ù[œÙWÚ[\ÜÜ›ÝÜ×Ø[™Ü™XXÚ\×ÝZ[

HÂˆ]]]Ø\ÙNˆØ\ÙQš[HBˆÙ\™WÚœÛÛŽŽ™œ›ÛWÜÝŠ[˜ÛYWÜÝˆJ‹‹‹Ùš^\™\ËØÚ\ØÛÜœ™XÝ™\ÜË˜Ø\ÙKšœÛÛˆŠJBˆ™^XÝ
˜ÛÜœ™XÝ™\ÜÈš^\™H\œÙ\ÈŠNÂˆ][\]HHØ\ÙBˆ›[šÜÂˆ™š\œÝ

Bˆ™^XÝ
™š^\™H\ÈH™[][ÛœÚ\ŠBˆ˜ÛÛ™J
NÂˆØ\ÙK›[šÜÈH
‹ŒLÌ
Bˆ›X\
[™^Âˆ]]][šÈH[\]K˜ÛÛ™J
NÂˆ[šË˜ÛÛ›™XÝ[Û—ÚYH›Ü›X]J”Õ‘TÔË^Ú[™^Œ_HŠNÂˆ[šÂˆJBˆ˜ÛÛXÝ

NÂ‚ˆ]]]\H\Ž˜]]ÛX][Û—ØÛÛ^
Ø\ÙK‹Ý\Û[šË\™XÛÜ™]š\X[^˜][Û‹˜Ø\ÙKšœÛÛˆŠNÂˆ\œYÙHHÝ\\ŽŽ•ÛÜšÜÜXÙTYÙNŽ‘]NÂˆ\™]WÛ[ÙHHÝ\\ŽŽ‘]S[ÙNŽ”™[][ÛœÚ\ÎÂˆ\›[š×ÝX›WÝšY]ÈHÝ\\ŽŽ“[šÕX›UšY]ÎŽ“[šÔ™XÛÜ™ÎÂˆ]ÛÛ^HYÝZNŽÛÛ^Ž™Y˜][

NÂˆ]]]œ˜[YHHYœ˜[YNŽ‘œ˜[YNŽ—Û™]×ÚÚ]\Ý

NÂˆ]š\œÝH™[™\—ÚXY\Ü×Ø\Ùœ˜[YJ	˜ÛÛ^	›]]\	›]]œ˜[YKŒ™XÎŽ›™]Ê
JNÂˆ\ÜÙ\JˆÛÛXÝÚXY\Ü×Ý^Ê	™š\œÝ
Bˆš]\Š
Bˆ˜[žJ^^˜ÛÛZ[œÊŒL[šÈ™XÛÜ™ÈŠJKˆœ™XÛÜ™ÛÝ[ÚÝ[™[XZ[ˆš\ÚX›NÈ™[™\™Y^ˆÎßH‹ˆÛÛXÝÚXY\Ü×Ý^Ê	™š\œÝ
Bˆ
NÂˆ]š\œÝÜ›ÝÜÈHÛÛXÝÚXY\Ü×Ý^Ê	™š\œÝ
Bˆš]\Š
Bˆ™š[\Š^^œÝ\×ÝÚ]
”Õ‘TÔËHŠJBˆ˜ÛÝ[

NÂˆ\ÜÙ\Jˆš\œÝÜ›ÝÜÈˆ	‰ˆš\œÝÜ›ÝÜÈLˆ›Û›HšY]ÜÜ›ÝÜÈÚÝ[Z[ÈÛÝÙš\œÝÜ›ÝÜßH‚ˆ
NÂ‚ˆ]]]Z[H™XÎŽ›™]Ê
NÂˆ›ÜˆÝ\[ˆ‹ŒÌˆÂˆZ[H™[™\—ÚXY\Ü×Ø\Ùœ˜[YWØ]
ˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆ
Ý\
ÈJH\ÈÈŒŒˆ™XÈVÂˆYÝZNŽ‘]™[Ž”Ú[\“[Ý™Y
YÝZNŽœÜÌŠLŒÌŒ
JKˆYÝZNŽ‘]™[Ž“[Ý\ÙUÚY[Âˆ[š]ˆYÝZNŽ“[Ý\ÙUÚY[[š]Ž”Ú[ˆ[NˆYÝZNŽ™XÌŠŒLŒÌŒ
Kˆ[ÙYšY\œÎˆYÝZNŽ“[ÙYšY\œÎŽ™Y˜][

KˆKˆKˆYÝZNŽ™XÌŠMŒLŒ
Kˆ
NÂˆYˆš[™ÚXY\Ü×Ý^ÜÚ[
	Z[”Õ‘TÔËLNNNHŠKš\×ÜÛÛYJ
HÂˆœ™XZÎÂˆBˆBˆ\ÜÙ\Jˆš[™ÚXY\Ü×Ý^ÜÚ[
	Z[”Õ‘TÔËLNNNHŠKš\×ÜÛÛYJ
Kˆš\X[^™Y[šÈ™XÛÜ™È]\ÝØÜ›ÛÈH\ÝÙˆL[\ÜY™XÛÜ™ÎÈš\ÚX›HQÎˆÎßH‹ˆÛÛXÝÚXY\Ü×Ý^Ê	Z[
Bˆš[×Ú]\Š
Bˆ™š[\Š^^œÝ\×ÝÚ]
”Õ‘TÔËHŠJBˆ˜ÛÛXÝŽ™XÏÏŠ
Bˆ
NÂˆB‚ˆÖÝ\ÝBˆ›ˆ˜\YÙ›Û\—Û˜]šYØ][Û—Ù\ØØ\™×ÜÝ[WÜ›ÝÜ×Ø[™ÛÜ[œ×ÜÙ[XÝYØØ\ÙJ
HÂˆ]\™XÝÜžHHÝŽ™[ŽŽ[\Ù\Š
Kš›Ú[Š›Ü›X]Jˆ˜\˜Ú[›ÝX›ÛÚËXØ\ÙK\XÚÙ\‹[˜]šYØ][Û‹^ßH‹ˆ]ZYŽ›™]×Ý

Bˆ
JNÂˆ]ØÛX[\H[\Ü˜\žPØ\ÙQ\™XÝÜžJ\™XÝÜžK˜ÛÛ™J
JNÂˆ]š\œÝH\™XÝÜžKš›Ú[Š™š\œÝŠNÂˆ]ÙXÛÛ™H\™XÝÜžKš›Ú[ŠœÙXÛÛ™ŠNÂˆÝŽ™œÎŽ˜Ü™X]WÙ\—Ø[
	™š\œÝ
K™^XÝ
˜Ü™X]Hš\œÝXÚÙ\ˆ›Û\ˆŠNÂˆÝŽ™œÎŽ˜Ü™X]WÙ\—Ø[
	œÙXÛÛ™
K™^XÝ
˜Ü™X]HÙXÛÛ™XÚÙ\ˆ›Û\ˆŠNÂˆÝŽ™œÎŽÜš]Jš\œÝš›Ú[ŠœÝ[K˜Ø\ÙKšœÛÛˆŠKˆžßHŠK™^XÝ
Üš]HÝ[HØ\ÙH›ÝÈŠNÂˆ]Ù[XÝYÜ]HÙXÛÛ™š›Ú[ŠœÙ[XÝY˜Ø\ÙKšœÛÛˆŠNÂˆÝŽ™œÎŽÜš]Jˆ	œÙ[XÝYÜ]ˆ[˜ÛYWØž]\ÈJ‹‹‹Ùš^\™\ËØÚ\ØÛÜœ™XÝ™\ÜË˜Ø\ÙKšœÛÛˆŠKˆ
Bˆ™^XÝ
Üš]H˜[YÙ[XÝYØ\ÙHŠNÂˆ]Ø\ÙNˆØ\ÙQš[HBˆÙ\™WÚœÛÛŽŽ™œ›ÛWÜÝŠ[˜ÛYWÜÝˆJ‹‹‹Ùš^\™\ËØÚ\ØÛÜœ™XÝ™\ÜË˜Ø\ÙKšœÛÛˆŠJBˆ™^XÝ
˜ÛÜœ™XÝ™\ÜÈš^\™H\ÈH˜[YØ\ÙHŠNÂˆ]XÝ]™WÜ]H\™XÝÜžKš›Ú[Š˜XÝ]™K˜Ø\ÙKšœÛÛˆŠNÂˆ]]]\H\Ž˜]]ÛX][Û—ØÛÛ^
Ø\ÙK	˜XÝ]™WÜ]×ÜÝš[™×ÛÜÜÞJ
JNÂˆ]ÛÛ^HYÝZNŽÛÛ^Ž™Y˜][

NÂˆ]]]œ˜[YHHYœ˜[YNŽ‘œ˜[YNŽ—Û™]×ÚÚ]\Ý

NÂˆ]]][YHHŒÂˆ]ÛÛ˜\ˆH™[™\—ÚXY\Ü×Ø\Ùœ˜[YJ	˜ÛÛ^	›]]\	›]]œ˜[YK[YK™XÎŽ›™]Ê
JNÂˆ]Ùš[HHÛXÚ×ÚXY\Ü×Ýš\ÚX›WÝ^
ˆ	˜ÛÛ^	›]]\	›]]œ˜[YK	›]][YK	ÛÛ˜\‹‘š[H‹ˆ
NÂˆ[YH
ÏHKŒÈŒŒÂˆ]Y[HH™[™\—ÚXY\Ü×Ø\Ùœ˜[YJ	˜ÛÛ^	›]]\	›]]œ˜[YK[YK™XÎŽ›™]Ê
JNÂˆ]ÛÜ[ˆHÛXÚ×ÚXY\Ü×Ýš\ÚX›WÝ^
ˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆ	›]][YKˆ	›Y[Kˆ“Ü[ˆØ\Ùx )ˆ‹ˆ
NÂˆ\˜Ø\ÙWÛÜ[—Ù\™XÝÜžHHÙXÛÛ™×ÜÝš[™×ÛÜÜÞJ
Kš[×ÛÝÛ™Y

NÂˆ[YH
ÏHKŒÈŒŒÂˆ][š]X[ÜXÚÙ\ˆBˆ™[™\—ÚXY\Ü×Ø\Ùœ˜[YJ	˜ÛÛ^	›]]\	›]]œ˜[YK[YK™XÎŽ›™]Ê
JNÂˆ]ÙÛÈHÛXÚ×ÚXY\Ü×Ýš\ÚX›WÝ^
ˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆ	›]][YKˆ	š[š]X[ÜXÚÙ\‹ˆ‘ÛÈ‹ˆ
NÂˆØZ]Ù›Ü—ØØ\ÙWÛÜ[—Ù\™XÝÜžJ	›]]\	˜ÛÛ^
NÂˆ[YH
ÏHKŒÈŒŒÂˆ]XÚÙ\ˆH™[™\—ÚXY\Ü×Ø\Ùœ˜[YJ	˜ÛÛ^	›]]\	›]]œ˜[YK[YK™XÎŽ›™]Ê
JNÂˆ\ÜÙ\Jš[™ÚXY\Ü×Ý^ÜÚ[
	œXÚÙ\‹œÙ[XÝY˜Ø\ÙKšœÛÛˆŠKš\×ÜÛÛYJ
JNÂˆ\ÜÙ\Jš[™ÚXY\Ü×Ý^ÜÚ[
	œXÚÙ\‹œÝ[K˜Ø\ÙKšœÛÛˆŠKš\×Û›Û™J
JNÂˆ]Ù[XÝYHÛXÚ×ÚXY\Ü×Ýš\ÚX›WÝ^
ˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆ	›]][YKˆ	œXÚÙ\‹ˆœÙ[XÝY˜Ø\ÙKšœÛÛˆ‹ˆ
NÂˆ]ÛÜ[—ÜÙ[XÝYHÛXÚ×ÚXY\Ü×Ýš\ÚX›WÝ^
ˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆ	›]][YKˆ	œÙ[XÝYˆ“Ü[ˆÙ[XÝYØ\ÙH‹ˆ
NÂˆØZ]Ù›Ü—ØØ\ÙWÛØY
	›]]\	˜ÛÛ^
NÂˆ\ÜÙ\Ù\HJ\œÝ]\ËÐTÑHÐQQŠNÂˆ\ÜÙ\Ù\HJ\˜Ø\ÙWÜ]Ù[XÝYÜ]×ÜÝš[™×ÛÜÜÞJ
JNÂˆ\ÜÙ\Ù\HJ\˜Ø\ÙK™[]Y\Ë›[Š
K
NÂˆ\ÜÙ\Ù\HJ\˜Ø\ÙK›[šÜË›[Š
K
NÂˆB‚ˆÖÝ\ÝBˆ›ˆÛÛ\XÝÛÝ™\™›ÝÙYØØ\ÙWÜXÚÙ\—ÙÝZY\×Ý\Ù\—Ý×Û˜\œ›Ý×Ù›Û\Š
HÂˆ]\™XÝÜžHHÝŽ™[ŽŽ[\Ù\Š
Kš›Ú[Š›Ü›X]Jˆ˜\˜Ú[›ÝX›ÛÚËXØ\ÙK\XÚÙ\‹[Ý™\™›ÝË^ßH‹ˆ]ZYŽ›™]×Ý

Bˆ
JNÂˆ]ØÛX[\H[\Ü˜\žPØ\ÙQ\™XÝÜžJ\™XÝÜžK˜ÛÛ™J
JNÂˆÝŽ™œÎŽ˜Ü™X]WÙ\—Ø[
	™\™XÝÜžJK™^XÝ
˜Ü™X]HÝ™\™›ÝÙYØ\ÙH\™XÝÜžHŠNÂˆ›Üˆ[™^[ˆ‹Œ—ÌLÂˆÝŽ™œÎŽÜš]J\™XÝÜžKš›Ú[Š›Ü›X]J˜Ø\ÙK^Ú[™^ŒKšœÛÛˆŠJKˆžßHŠBˆ™^XÝ
Üš]HÝ™\™›ÝÈÝ™\ÜÈ[žHŠNÂˆBˆ]˜\œ›ÝÈH\™XÝÜžKš›Ú[Š\™Ù]Y›Û\ˆŠNÂˆÝŽ™œÎŽ˜Ü™X]WÙ\—Ø[
	›˜\œ›ÝÊK™^XÝ
˜Ü™X]H˜\œ›ÝÈ\™Ù]›Û\ˆŠNÂˆ]Ù[XÝYÜ]H˜\œ›ÝËš›Ú[ŠœÙ[XÝY˜Ø\ÙKšœÛÛˆŠNÂˆÝŽ™œÎŽÜš]Jˆ	œÙ[XÝYÜ]ˆ[˜ÛYWØž]\ÈJ‹‹‹Ùš^\™\ËØÚ\ØÛÜœ™XÝ™\ÜË˜Ø\ÙKšœÛÛˆŠKˆ
Bˆ™^XÝ
Üš]H˜[Y™\ÝYØ\ÙHŠNÂˆ]Ø\ÙNˆØ\ÙQš[HBˆÙ\™WÚœÛÛŽŽ™œ›ÛWÜÝŠ[˜ÛYWÜÝˆJ‹‹‹Ùš^\™\ËØÚ\ØÛÜœ™XÝ™\ÜË˜Ø\ÙKšœÛÛˆŠJBˆ™^XÝ
˜ÛÜœ™XÝ™\ÜÈš^\™H\ÈH˜[YØ\ÙHŠNÂˆ]]]\Bˆ\Ž˜]]ÛX][Û—ØÛÛ^
Ø\ÙK	™\™XÝÜžKš›Ú[Š˜XÝ]™K˜Ø\ÙKšœÛÛˆŠK×ÜÝš[™×ÛÜÜÞJ
JNÂˆ]ÛÛ^HYÝZNŽÛÛ^Ž™Y˜][

NÂˆ]]]œ˜[YHHYœ˜[YNŽ‘œ˜[YNŽ—Û™]×ÚÚ]\Ý

NÂˆ]šY]ÜÜHYÝZNŽ™XÌŠLŒLŒ
NÂˆ]]][YHHŒÂˆ]ÛÛ˜\ˆH™[™\—ÚXY\Ü×Ø\Ùœ˜[YWØ]
ˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆ[YKˆ™XÎŽ›™]Ê
KˆšY]ÜÜˆ
NÂˆ]Ùš[HHÛXÚ×ÚXY\Ü×Ýš\ÚX›WÝ^Ø]
ˆ	˜ÛÛ^	›]]\	›]]œ˜[YK	›]][YK	ÛÛ˜\‹‘š[H‹šY]ÜÜˆ
NÂˆ]Y[HH™[™\—ÚXY\Ü×Ø\Ùœ˜[YWØ]
ˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆ[YKˆ™XÎŽ›™]Ê
KˆšY]ÜÜˆ
NÂˆ]ÛÜ[ˆHÛXÚ×ÚXY\Ü×Ýš\ÚX›WÝ^Ø]
ˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆ	›]][YKˆ	›Y[Kˆ“Ü[ˆØ\Ùx )ˆ‹ˆšY]ÜÜˆ
NÂˆØZ]Ù›Ü—ØØ\ÙWÛÜ[—Ù\™XÝÜžJ	›]]\	˜ÛÛ^
NÂˆ\ÜÙ\Ù\HJ\˜Ø\ÙWÛÜ[—Ù[šY\Ë›[Š
K—Ì
NÂˆ\ÜÙ\J\˜Ø\ÙWÛÜ[—Ù[šY\×Ý[˜Ø]Y
NÂˆ[YH
ÏHKŒÈŒŒÂˆ]Ý™\™›ÝÈH™[™\—ÚXY\Ü×Ø\Ùœ˜[YWØ]
ˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆ[YKˆ™XÎŽ›™]Ê
KˆšY]ÜÜˆ
NÂˆ\ÜÙ\Jˆš[™ÚXY\Ü×Ý^ÜÚ[
ˆ	›Ý™\™›ÝËˆ‘›Û\ˆ\Ý[™È\È[Z]Y›Üˆ™\ÜÛœÚ]™[™\ÜËˆ[\ˆH˜\œ›ÝÙ\ˆ›Û\ˆÈÛÛ[YKˆ‚ˆ
Bˆš\×ÜÛÛYJ
Kˆ›Ý™\™›ÝÈÝZY[˜ÙHÚÝ[™[XZ[ˆš\ÚX›H[ˆÛÛ\XÝXÚÙ\ŽˆÎßH‹ˆÛÛXÝÚXY\Ü×Ý^Ê	›Ý™\™›ÝÊBˆ
NÂˆ\ÜÙ\Jš[™ÚXY\Ü×Ý^ÜÚ[
	›Ý™\™›ÝËœÙ[XÝY˜Ø\ÙKšœÛÛˆŠKš\×Û›Û™J
JNÂ‚ˆ\˜Ø\ÙWÛÜ[—Ù\™XÝÜžHH˜\œ›ÝË×ÜÝš[™×ÛÜÜÞJ
Kš[×ÛÝÛ™Y

NÂˆ]™Y›Ü™WÙÛÈH™[™\—ÚXY\Ü×Ø\Ùœ˜[YWØ]
ˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆ[YKˆ™XÎŽ›™]Ê
KˆšY]ÜÜˆ
NÂˆ]ÙÛÈHÛXÚ×ÚXY\Ü×Ýš\ÚX›WÝ^Ø]
ˆ	˜ÛÛ^	›]]\	›]]œ˜[YK	›]][YK	˜™Y›Ü™WÙÛË‘ÛÈ‹šY]ÜÜˆ
NÂˆØZ]Ù›Ü—ØØ\ÙWÛÜ[—Ù\™XÝÜžJ	›]]\	˜ÛÛ^
NÂˆ[YH
ÏHKŒÈŒŒÂˆ]˜\œ›ÝÙYH™[™\—ÚXY\Ü×Ø\Ùœ˜[YWØ]
ˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆ[YKˆ™XÎŽ›™]Ê
KˆšY]ÜÜˆ
NÂˆ]Ù[XÝYHÛXÚ×ÚXY\Ü×Ýš\ÚX›WÝ^Ø]
ˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆ	›]][YKˆ	›˜\œ›ÝÙYˆœÙ[XÝY˜Ø\ÙKšœÛÛˆ‹ˆšY]ÜÜˆ
NÂˆ]ÛÜ[—ÜÙ[XÝYHÛXÚ×ÚXY\Ü×Ýš\ÚX›WÝ^Ø]
ˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆ	›]][YKˆ	œÙ[XÝYˆ“Ü[ˆÙ[XÝYØ\ÙH‹ˆšY]ÜÜˆ
NÂˆØZ]Ù›Ü—ØØ\ÙWÛØY
	›]]\	˜ÛÛ^
NÂˆ\ÜÙ\Ù\HJ\œÝ]\ËÐTÑHÐQQŠNÂˆ\ÜÙ\Ù\HJ\˜Ø\ÙWÜ]Ù[XÝYÜ]×ÜÝš[™×ÛÜÜÞJ
JNÂˆ\ÜÙ\Ù\HJ\˜Ø\ÙK™[]Y\Ë›[Š
K
NÂˆB‚ˆÖÝ\ÝBˆ›ˆØ\ÙWÜXÚÙ\—Ù›Û\—ØÚ[™ÙWØØ[˜Ù[×ÝWÜÝ[WÜØØ[Š
HÂˆ]\™XÝÜžHHÝŽ™[ŽŽ[\Ù\Š
Kš›Ú[Š›Ü›X]Jˆ˜\˜Ú[›ÝX›ÛÚËXØ\ÙK\XÚÙ\‹XØ[˜Ù[^ßH‹ˆ]ZYŽ›™]×Ý

Bˆ
JNÂˆ]ØÛX[\H[\Ü˜\žPØ\ÙQ\™XÝÜžJ\™XÝÜžK˜ÛÛ™J
JNÂˆÝŽ™œÎŽ˜Ü™X]WÙ\—Ø[
	™\™XÝÜžJK™^XÝ
˜Ü™X]HØ[˜Ù[X›HXÚÙ\ˆ\™XÝÜžHŠNÂˆÝŽ™œÎŽÜš]J\™XÝÜžKš›Ú[Š˜Ø\ÙKšœÛÛˆŠKˆžßHŠK™^XÝ
Üš]HXÚÙ\ˆš^\™HŠNÂˆ]Ø\ÙNˆØ\ÙQš[HBˆÙ\™WÚœÛÛŽŽ™œ›ÛWÜÝŠ[˜ÛYWÜÝˆJ‹‹‹Ùš^\™\ËØÚ\ØÛÜœ™XÝ™\ÜË˜Ø\ÙKšœÛÛˆŠJBˆ™^XÝ
˜ÛÜœ™XÝ™\ÜÈš^\™H\ÈH˜[YØ\ÙHŠNÂˆ]]]\H\Ž˜]]ÛX][Û—ØÛÛ^
Ø\ÙK	™\™XÝÜžK×ÜÝš[™×ÛÜÜÞJ
JNÂˆ]ÛÛ^HYÝZNŽÛÛ^Ž™Y˜][

NÂˆ\œÚÝ×ØØ\ÙWÛÜ[—ÙX[ÙÊ	˜ÛÛ^
NÂˆ]Ø[˜Ù[][ÛˆH\ˆ˜Ø\ÙWÛÜ[—Ù\™XÝÜžWØØ[˜Ù[ˆ˜\×Ü™YŠ
Bˆ™^XÝ
™›Û\ˆØØ[ˆ\ÈHØ[˜Ù[][ÛˆÚÙ[ˆŠBˆ˜ÛÛ™J
NÂˆ\˜Ø\ÙWÛÜ[—Ù\™XÝÜžHH\™XÝÜžKš›Ú[Š›™^ŠK×ÜÝš[™×ÛÜÜÞJ
Kš[×ÛÝÛ™Y

NÂˆ\œ™Yœ™\ÚØØ\ÙWÛÜ[—Ù\™XÝÜžJ	˜ÛÛ^
NÂˆ\ÜÙ\JØ[˜Ù[][Û‹›ØY
Ý\\ŽŽ“Ü™\š[™ÎŽXÜ]Z\™JJNÂˆ\ÜÙ\J\˜Ø\ÙWÛÜ[—Ù\™XÝÜžWÛØY[™ÊNÂˆ\ÜÙ\J\˜Ø\ÙWÛÜ[—Ù\™XÝÜžWÝÛÜšÙ\‹š\×ÜÛÛYJ
JNÂ‚ˆ][™XYWØØ[˜Ù[YHÝ\\ŽŽ]ÛZXÐ›ÛÛŽ›™]ÊYJNÂˆ\ÜÙ\Ù\HJˆÝ\\ŽŽœ™XYØØ\ÙWÛÜ[—Ù\™XÝÜžJ	™\™XÝÜžK	˜[™XYWØØ[˜Ù[Y
Bˆ™^XÝÙ\œŠ˜Ø[˜Ù[YØØ[œÈÝÜ™Y›Ü™H™XY[™È[šY\ÈŠKˆ™›Û\ˆØØ[ˆØ[˜Ù[Y‚ˆ
NÂˆ\˜Ø[˜Ù[ØØ\ÙWÛÜ[—Ù\™XÝÜžWÜØØ[Š
NÂˆ\ÜÙ\JX\˜Ø\ÙWÛÜ[—Ù\™XÝÜžWÛØY[™ÊNÂˆ\ÜÙ\J\˜Ø\ÙWÛÜ[—Ù\™XÝÜžWÝÛÜšÙ\‹š\×Û›Û™J
JNÂˆ\ÜÙ\J\˜Ø\ÙWÛÜ[—Ù\™XÝÜžWØØ[˜Ù[š\×Û›Û™J
JNÂˆB‚ˆÖÝ\ÝBˆ›ˆØ\ÙWÜXÚÙ\—ÝÛÜšÙ\—ÜÝ\Ù˜Z[\™WÜÝÜ×ÜÜ[›™\—Ø[™ÜÚÝÜ×Ù\œ›ÜŠ
HÂˆ]Ø\ÙNˆØ\ÙQš[HBˆÙ\™WÚœÛÛŽŽ™œ›ÛWÜÝŠ[˜ÛYWÜÝˆJ‹‹‹Ùš^\™\ËØÚ\ØÛÜœ™XÝ™\ÜË˜Ø\ÙKšœÛÛˆŠJBˆ™^XÝ
˜ÛÜœ™XÝ™\ÜÈš^\™H\ÈH˜[YØ\ÙHŠNÂˆ]]]\H\Ž˜]]ÛX][Û—ØÛÛ^
Ø\ÙK‹Ý\ØØ\ÙK\XÚÙ\‹\Ý\˜Ø\ÙKšœÛÛˆŠNÂˆ]ÛÛ^HYÝZNŽÛÛ^Ž™Y˜][

NÂˆ]]]œ˜[YHHYœ˜[YNŽ‘œ˜[YNŽ—Û™]×ÚÚ]\Ý

NÂˆ]]][YHHŒÂˆ]ÛÛ˜\ˆH™[™\—ÚXY\Ü×Ø\Ùœ˜[YJ	˜ÛÛ^	›]]\	›]]œ˜[YK[YK™XÎŽ›™]Ê
JNÂˆ]Ùš[HHÛXÚ×ÚXY\Ü×Ýš\ÚX›WÝ^
ˆ	˜ÛÛ^	›]]\	›]]œ˜[YK	›]][YK	ÛÛ˜\‹‘š[H‹ˆ
NÂˆ[YH
ÏHKŒÈŒŒÂˆ]Y[HH™[™\—ÚXY\Ü×Ø\Ùœ˜[YJ	˜ÛÛ^	›]]\	›]]œ˜[YK[YK™XÎŽ›™]Ê
JNÂˆ]ÛÜ[ˆHÛXÚ×ÚXY\Ü×Ýš\ÚX›WÝ^
ˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆ	›]][YKˆ	›Y[Kˆ“Ü[ˆØ\Ùx )ˆ‹ˆ
NÂˆØZ]Ù›Ü—ØØ\ÙWÛÜ[—Ù\™XÝÜžJ	›]]\	˜ÛÛ^
NÂˆ\˜Ø\ÙWÛÜ[—Ù\™XÝÜžWÛØY[™ÈHYNÂˆ\œÙ]ØØ\ÙWÛÜ[—Ù\™XÝÜžWÝÛÜšÙ\Š\œŠˆ˜ÛÝ[›ÝÝ\˜XÚÙÜ›Ý[™›Û\ˆØØ[Žˆ™\ÛÝ\˜ÙH[Z]‹š[Ê
Kˆ
JNÂ‚ˆ\ÜÙ\JX\˜Ø\ÙWÛÜ[—Ù\™XÝÜžWÛØY[™ÊNÂˆ\ÜÙ\J\˜Ø\ÙWÛÜ[—Ù\™XÝÜžWÝÛÜšÙ\‹š\×Û›Û™J
JNÂˆ\ÜÙ\Ù\HJˆ\˜Ø\ÙWÛÜ[—Ù\™XÝÜžWÙ\œ›Ü‹˜\×Ù\™YŠ
KˆÛÛYJ˜ÛÝ[›ÝÝ\˜XÚÙÜ›Ý[™›Û\ˆØØ[Žˆ™\ÛÝ\˜ÙH[Z]ŠBˆ
NÂˆ[YH
ÏHKŒÈŒŒÂˆ]Ú\\ÈH™[™\—ÚXY\Ü×Ø\Ùœ˜[YJ	˜ÛÛ^	›]]\	›]]œ˜[YK[YK™XÎŽ›™]Ê
JNÂˆ\ÜÙ\Jˆš[™ÚXY\Ü×Ý^ÜÚ[
	œÚ\\ËÛÝ[›Ý™XY\È›Û\ŽˆŠKš\×ÜÛÛYJ
Kˆ™›Û\ˆØØ[ˆÝ\\˜Z[\™H\Èš\ÚX›NˆÎßH‹ˆÛÛXÝÚXY\Ü×Ý^Ê	œÚ\\ÊBˆ
NÂˆ\ÜÙ\Jš[™ÚXY\Ü×Ý^ÜÚ[
	œÚ\\Ëœ™\ÛÝ\˜ÙH[Z]ŠKš\×ÜÛÛYJ
JNÂˆ\ÜÙ\Jš[™ÚXY\Ü×Ý^ÜÚ[
	œÚ\\ËØ[˜Ù[ŠKš\×ÜÛÛYJ
JNÂˆB‚ˆÖÝ\ÝBˆ›ˆØ\ÙWÜXÚÙ\—ÜØØ[œ×Û\™ÙWÙ›Û\œ×ÛÙ™—ÝWÝZWÝ™XYØ[™Ø›Ý[™×Ü™\Ý[Ê
HÂˆ]\™XÝÜžHHÝŽ™[ŽŽ[\Ù\Š
Kš›Ú[Š›Ü›X]Jˆ˜\˜Ú[›ÝX›ÛÚËXØ\ÙK\XÚÙ\‹\Ý™\ÜË^ßH‹ˆ]ZYŽ›™]×Ý

Bˆ
JNÂˆÝŽ™œÎŽ˜Ü™X]WÙ\—Ø[
	™\™XÝÜžJK™^XÝ
˜Ü™X]HXÚÙ\ˆÝ™\ÜÈ\™XÝÜžHŠNÂˆ›Üˆ[™^[ˆ
‹Œ—ÌL
Kœ™]Š
HÂˆÝŽ™œÎŽÜš]J\™XÝÜžKš›Ú[Š›Ü›X]J˜Ø\ÙK^Ú[™^ŒKšœÛÛˆŠJKˆžßHŠK[Ü˜\

NÂˆBˆ]Ø\ÙNˆØ\ÙQš[HBˆÙ\™WÚœÛÛŽŽ™œ›ÛWÜÝŠ[˜ÛYWÜÝˆJ‹‹‹Ùš^\™\ËØÚ\ØÛÜœ™XÝ™\ÜË˜Ø\ÙKšœÛÛˆŠJBˆ™^XÝ
˜ÛÜœ™XÝ™\ÜÈš^\™H\ÈH˜[YØ\ÙHŠNÂˆ]]]\H\Ž˜]]ÛX][Û—ØÛÛ^
Ø\ÙK	™\™XÝÜžK×ÜÝš[™×ÛÜÜÞJ
JNÂˆ]ÛÛ^HYÝZNŽÛÛ^Ž™Y˜][

NÂˆ]Ý\YHÝŽ[YNŽ’[œÝ[Ž››ÝÊ
NÂˆ\œÚÝ×ØØ\ÙWÛÜ[—ÙX[ÙÊ	˜ÛÛ^
NÂˆ]™\]Y\ÝÙ[\ÙYHÝ\Y™[\ÙY

NÂˆ\ÜÙ\Jˆ™\]Y\ÝÙ[\ÙYÝŽ[YNŽ‘\˜][ÛŽŽ™œ›ÛWÛZ[\ÊL
Kˆ›Ü[š[™ÈHXÚÙ\ˆÚÝ[Û›H\Ü]Ú›Û\ˆØØ[›š[™ËÛÚÈÜ™\]Y\ÝÙ[\ÙYßH‚ˆ
NÂˆ\ÜÙ\J\˜Ø\ÙWÛÜ[—Ù\™XÝÜžWÛØY[™ÊNÂˆ\ÜÙ\J\˜Ø\ÙWÛÜ[—Ù\™XÝÜžWÝÛÜšÙ\‹š\×ÜÛÛYJ
JNÂˆØZ]Ù›Ü—ØØ\ÙWÛÜ[—Ù\™XÝÜžJ	›]]\	˜ÛÛ^
NÂˆ\ÜÙ\Ù\HJ\˜Ø\ÙWÛÜ[—Ù[šY\Ë›[Š
K—Ì
NÂˆ\ÜÙ\J\˜Ø\ÙWÛÜ[—Ù[šY\×Ý[˜Ø]Y
NÂˆ\ÜÙ\J\˜Ø\ÙWÛÜ[—Ù\™XÝÜžWÙ\œ›Ü‹š\×Û›Û™J
JNÂˆ\ÜÙ\Ù\HJˆ\˜Ø\ÙWÛÜ[—Ù[šY\ÖÌKŒ™š[WÛ˜[YJ
K[Ü˜\

Kˆ˜Ø\ÙKLšœÛÛˆ‹ˆH›Ý[™YXÚÙ\ˆÚÝ[ÚÝÈH[X™]XØ[HX\›Y\ÝØ\Ù\È‚ˆ
NÂˆ\ÜÙ\Ù\HJˆ\˜Ø\ÙWÛÜ[—Ù[šY\Ë›\Ý

K[Ü˜\

KŒ™š[WÛ˜[YJ
K[Ü˜\

Kˆ˜Ø\ÙKLNNNKšœÛÛˆ‹ˆH›Ý[™YXÚÙ\ˆÚÝ[ÛZ]]\ˆØ\Ù\ÈÛÛœÚ\Ý[H‚ˆ
NÂˆ›Ü
\
NÂˆÝŽ™œÎŽœ™[[Ý™WÙ\—Ø[
	™\™XÝÜžJK™^XÝ
œ™[[Ý™HXÚÙ\ˆÝ™\ÜÈ\™XÝÜžHŠNÂˆB‚ˆÖÝ\ÝBˆÖÚYÛ›Ü™HH›ÜZ[ˆŒËY[žHØ\ÙK\XÚÙ\ˆØØ[ˆ[™RH™\ÜÛœÚ]™[™\ÜÈÝ™\ÜÈ—Bˆ›ˆØ\ÙWÜXÚÙ\—ÜØØ[œ×Ø™^[Û™Ù[žWØØ\ÝÚ]Ý]Ø›ØÚÚ[™×ÝZJ
HÂˆ\ÙHÝŽ[YNŽ’[œÝ[Â‚ˆÛÛœÝ’SWÐÓÕS•ˆ\Ú^™HHŒÍLÂˆ]\™XÝÜžHBˆÝŽ™[ŽŽ[\Ù\Š
Kš›Ú[Š›Ü›X]J˜\˜Ú[›ÝX›ÛÚËXØ\ÙK\XÚÙ\‹LŒË^ßH‹]ZYŽ›™]×Ý

JJNÂˆ]ØÛX[\H[\Ü˜\žPØ\ÙQ\™XÝÜžJ\™XÝÜžK˜ÛÛ™J
JNÂˆÝŽ™œÎŽ˜Ü™X]WÙ\—Ø[
	™\™XÝÜžJK™^XÝ
˜Ü™X]HŒËY[žHXÚÙ\ˆ\™XÝÜžHŠNÂˆ›Üˆ[™^[ˆ
‹‘’SWÐÓÕS•
Kœ™]Š
HÂˆÝŽ™œÎŽÜš]J\™XÝÜžKš›Ú[Š›Ü›X]J˜Ø\ÙK^Ú[™^Œ_KšœÛÛˆŠJKˆžßHŠBˆ™^XÝ
Üš]HÞ[]XÈØ\ÙH[žHŠNÂˆB‚ˆ]Ø\ÙNˆØ\ÙQš[HBˆÙ\™WÚœÛÛŽŽ™œ›ÛWÜÝŠ[˜ÛYWÜÝˆJ‹‹‹Ùš^\™\ËØÚ\ØÛÜœ™XÝ™\ÜË˜Ø\ÙKšœÛÛˆŠJBˆ™^XÝ
˜ÛÜœ™XÝ™\ÜÈš^\™H\ÈH˜[YØ\ÙHŠNÂˆ]]]\H\Ž˜]]ÛX][Û—ØÛÛ^
Ø\ÙK	™\™XÝÜžK×ÜÝš[™×ÛÜÜÞJ
JNÂˆ]ÛÛ^HYÝZNŽÛÛ^Ž™Y˜][

NÂˆ]]]œ˜[YHHYœ˜[YNŽ‘œ˜[YNŽ—Û™]×ÚÚ]\Ý

NÂˆ]šY]ÜÜHYÝZNŽ™XÌŠWÌŒLŒ
NÂˆ]Ý\YH[œÝ[Ž››ÝÊ
NÂˆ\œÚÝ×ØØ\ÙWÛÜ[—ÙX[ÙÊ	˜ÛÛ^
NÂˆ]\Ü]ÚÛ\ÈHÝ\Y™[\ÙY

K˜\×ÜÙXÜ×Ù

H
ˆWÌŒÂˆ\ÜÙ\Jˆ\Ü]ÚÛ\ÈLŒˆœXÚÙ\ˆ\Ü]ÚÛÚÈÙ\Ü]ÚÛ\Î‹ŒßH\È‚ˆ
NÂˆ\ÜÙ\J\˜Ø\ÙWÛÜ[—Ù\™XÝÜžWÛØY[™ÊNÂˆ\ÜÙ\J\˜Ø\ÙWÛÜ[—Ù\™XÝÜžWÝÛÜšÙ\‹š\×ÜÛÛYJ
JNÂ‚ˆ]XY[™HHÝ\Y
ÈÝŽ[YNŽ‘\˜][ÛŽŽ™œ›ÛWÜÙXÜÊLŒ
NÂˆ]]][YHHŒÂˆ]]]œ˜[YWØÛÝ[H\Ú^™NÂˆ]]]X^Ùœ˜[YWÛœÈHLLŽÂˆ]]]Ø]×ÛØY[™×Ú[™XØ]ÜˆH˜[ÙNÂˆ]]]]\ÝÜÚ\\ÈH™XÎŽ›™]Ê
NÂˆÚ[H\˜Ø\ÙWÛÜ[—Ù\™XÝÜžWÝÛÜšÙ\‹š\×ÜÛÛYJ
HÂˆ\ÜÙ\J[œÝ[Ž››ÝÊ
HXY[™KŒŒËY[žH›Û\ˆØØ[ˆÛÛ\]\ÈŠNÂˆ[YH
ÏHKŒÈŒŒÂˆ]œ˜[YWÜÝ\YH[œÝ[Ž››ÝÊ
NÂˆ]\ÝÜÚ\\ÈH™[™\—ÚXY\Ü×Ø\Ùœ˜[YWØ]
ˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆ[YKˆ™XÎŽ›™]Ê
KˆšY]ÜÜˆ
NÂˆX^Ùœ˜[YWÛœÈHX^Ùœ˜[YWÛœË›X^
œ˜[YWÜÝ\Y™[\ÙY

K˜\×Û˜[›ÜÊ
JNÂˆœ˜[YWØÛÝ[
ÏHNÂˆØ]×ÛØY[™×Ú[™XØ]ÜˆH\˜Ø\ÙWÛÜ[—Ù\™XÝÜžWÛØY[™ÎÂˆÝŽ™XYŽœÛY\
ÝŽ[YNŽ‘\˜][ÛŽŽ™œ›ÛWÛZ[\ÊJJNÂˆBˆ]ØØ[—Ù[\ÙYÛ\ÈHÝ\Y™[\ÙY

K˜\×ÜÙXÜ×Ù

H
ˆWÌŒÂˆ][žWØÛÝ[H\˜Ø\ÙWÛÜ[—Ù[šY\Ë›[Š
NÂˆ\ÜÙ\Ù\HJ[žWØÛÝ[—Ì
NÂˆ\ÜÙ\J\˜Ø\ÙWÛÜ[—Ù[šY\×Ý[˜Ø]Y
NÂˆ\ÜÙ\J\˜Ø\ÙWÛÜ[—Ù\™XÝÜžWÙ\œ›Ü‹š\×Û›Û™J
JNÂˆ\ÜÙ\J\˜Ø\ÙWÛÜ[—Ù[šY\Ëš]\Š
K˜[

]\×Ù\™XÝÜžJ_ÂˆZ\×Ù\™XÝÜžBˆ	‰ˆ]ˆ™^[œÚ[ÛŠ
Bˆš\×ÜÛÛYWØ[™
^[œÚ[ÛŸ^[œÚ[Û‹™\WÚYÛ›Ü™WØ\ØÚZWØØ\ÙJšœÛÛˆŠJBˆJJNÂˆ\ÜÙ\J\˜Ø\ÙWÛÜ[—Ù[šY\ËÚ[™ÝÜÊŠK˜[
Z\ŸÂˆZ\–ÌBˆŒˆ™š[WÛ˜[YJ
Bˆ[Ü˜\ÛÜ—ÙY˜][

Bˆ×ÜÝš[™×ÛÜÜÞJ
Bˆ×ÛÝÙ\˜Ø\ÙJ
BˆHZ\–ÌWBˆŒˆ™š[WÛ˜[YJ
Bˆ[Ü˜\ÛÜ—ÙY˜][

Bˆ×ÜÝš[™×ÛÜÜÞJ
Bˆ×ÛÝÙ\˜Ø\ÙJ
BˆJJNÂˆ\ÜÙ\JˆØ]×ÛØY[™×Ú[™XØ]Ü‹ˆHRHÚÝ[™[™\ˆÚ[H˜XÚÙÜ›Ý[™›Û\ˆ[[Y\˜][Ûˆ\È[ˆ›ÙÜ™\ÜÈ‚ˆ
NÂˆ\ÜÙ\Jˆš[™ÚXY\Ü×Ý^ÜÚ[
	›]\ÝÜÚ\\Ë˜Ø\ÙKLšœÛÛˆŠKš\×ÜÛÛYJ
Kˆ˜›Ý[™YÛÜY™\Ý[ÈÚÝ[[˜ÛYHHX\›Y\Ýš[[˜[YH‚ˆ
NÂˆ]š\œÝÜ›ÝÈHš[™ÚXY\Ü×Ý^ÜÚ[
	›]\ÝÜÚ\\Ë˜Ø\ÙKLšœÛÛˆŠBˆ™^XÝ
™š\œÝÛÜYØ\ÙH›ÝÈ\Èš\ÚX›HŠNÂˆ]]]Z[ÜÚ\\ÈH]\ÝÜÚ\\ÎÂˆ›ÜˆÈ[ˆ‹ŒLÂˆYˆš[™ÚXY\Ü×Ý^ÜÚ[
	Z[ÜÚ\\Ë˜Ø\ÙKLNNNKšœÛÛˆŠKš\×ÜÛÛYJ
HÂˆœ™XZÎÂˆBˆ[YH
ÏHKŒÈŒŒÂˆ™[™\—ÚXY\Ü×Ø\Ùœ˜[YWØ]
ˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆ[YKˆ™XÈVÂˆYÝZNŽ‘]™[Ž”Ú[\“[Ý™Y
š\œÝÜ›ÝÊKˆYÝZNŽ‘]™[Ž“[Ý\ÙUÚY[Âˆ[š]ˆYÝZNŽ“[Ý\ÙUÚY[[š]Ž”Ú[ˆ[NˆYÝZNŽ™XÌŠŒLWÌŒ
Kˆ[ÙYšY\œÎˆYÝZNŽ“[ÙYšY\œÎŽ™Y˜][

KˆKˆKˆšY]ÜÜˆ
NÂˆ[YH
ÏHKŒÈŒŒÂˆZ[ÜÚ\\ÈH™[™\—ÚXY\Ü×Ø\Ùœ˜[YWØ]
ˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆ[YKˆ™XÎŽ›™]Ê
KˆšY]ÜÜˆ
NÂˆBˆ]Z[Ü›ÝÈHš[™ÚXY\Ü×Ý^ÜÚ[
	Z[ÜÚ\\Ë˜Ø\ÙKLNNNKšœÛÛˆŠBˆ™^XÝ
š\X[^™YØÜ›Û™XXÚ\ÈHš[˜[™]Z[™YØ\ÙH›ÝÈŠNÂˆ]ÝZ[ÜÙ[XÝYBˆÛXÚ×ÚXY\Ü×ÜÚ[
	˜ÛÛ^	›]]\	›]]œ˜[YK	›]][YKZ[Ü›ÝÊNÂˆ\ÜÙ\J\˜Ø\ÙWÜ]Ú[œ]™[™×ÝÚ]
˜Ø\ÙKLNNNKšœÛÛˆŠJNÂˆ\ÜÙ\JˆX^Ùœ˜[YWÛœÈM—ÍÌÌˆ˜Ø\ÙK\XÚÙ\ˆRHœ˜[YHÛÚÈÛX^Ùœ˜[YWÛœßHœÈ‚ˆ
NÂˆ\š[ˆJˆÐTÑWÔPÒÑT—ÌŒÈš[\Ï^Ñ’SWÐÓÕS•Hš\ÚX›O^ßH[˜Ø]Y^ßH\Ü]ÚÛ\Ï^Ù\Ü]ÚÛ\Î‹ŒßHØØ[—Ù[\ÙYÛ\Ï^ÜØØ[—Ù[\ÙYÛ\Î‹ŒßHœ˜[Y\Ï^Ùœ˜[YWØÛÝ[HX^Ùœ˜[YWÛ\Ï^Î‹ŒßH‹ˆ[žWØÛÝ[ˆ\˜Ø\ÙWÛÜ[—Ù[šY\×Ý[˜Ø]YˆX^Ùœ˜[YWÛœÈ\ÈÈWÌÌŒˆ
NÂˆB‚ˆÖÝ\ÝBˆ›ˆØ\ÙWÜXÚÙ\—Ù\ØØ\™×ÜÝ[WÙ›Û\—Ü™\Ý[×ÝÚ]Ý]ÛX]š[™×ÜÜ[›™\—ØXÝ]™J
HÂˆ]\™XÝÜžHHÝŽ™[ŽŽ[\Ù\Š
Kš›Ú[Š›Ü›X]Jˆ˜\˜Ú[›ÝX›ÛÚËXØ\ÙK\XÚÙ\‹\Ý[K^ßH‹ˆ]ZYŽ›™]×Ý

Bˆ
JNÂˆÝŽ™œÎŽ˜Ü™X]WÙ\—Ø[
	™\™XÝÜžJK™^XÝ
˜Ü™X]HÝ[HXÚÙ\ˆ\™XÝÜžHŠNÂˆ]Ø\ÙNˆØ\ÙQš[HBˆÙ\™WÚœÛÛŽŽ™œ›ÛWÜÝŠ[˜ÛYWÜÝˆJ‹‹‹Ùš^\™\ËØÚ\ØÛÜœ™XÝ™\ÜË˜Ø\ÙKšœÛÛˆŠJBˆ™^XÝ
˜ÛÜœ™XÝ™\ÜÈš^\™H\ÈH˜[YØ\ÙHŠNÂˆ]]]\H\Ž˜]]ÛX][Û—ØÛÛ^
Ø\ÙK	™\™XÝÜžK×ÜÝš[™×ÛÜÜÞJ
JNÂˆ]ÛÛ^HYÝZNŽÛÛ^Ž™Y˜][

NÂˆ\œÚÝ×ØØ\ÙWÛÜ[—ÙX[ÙÊ	˜ÛÛ^
NÂˆ\˜Ø\ÙWÛÜ[—Ù\™XÝÜžHH\™XÝÜžBˆš›Ú[Š\YX][›Ý\ÝX›Z]YŠBˆ×ÜÝš[™×ÛÜÜÞJ
Bˆš[×ÛÝÛ™Y

NÂˆØZ]Ù›Ü—ØØ\ÙWÛÜ[—Ù\™XÝÜžJ	›]]\	˜ÛÛ^
NÂˆ\ÜÙ\J\˜Ø\ÙWÛÜ[—Ù[šY\Ëš\×Ù[\J
JNÂˆ\ÜÙ\JX\˜Ø\ÙWÛÜ[—Ù\™XÝÜžWÛØY[™ÊNÂˆ\ÜÙ\J\˜Ø\ÙWÛÜ[—Ù\™XÝÜžWÙ\œ›Ü‹š\×Û›Û™J
JNÂˆ›Ü
\
NÂˆÝŽ™œÎŽœ™[[Ý™WÙ\—Ø[
	™\™XÝÜžJK™^XÝ
œ™[[Ý™HÝ[HXÚÙ\ˆ\™XÝÜžHŠNÂˆB‚ˆÖÝ\ÝBˆ›ˆÛÛ\XÝØØ\ÙWÜXÚÙ\—Ü™\Ü×Ø˜YÙ›Û\—Ø[™Ü™XÛÝ™\œ×ØY\—ÙÛÊ
HÂˆ]›ÛÝHÝŽ™[ŽŽ[\Ù\Š
Kš›Ú[Š›Ü›X]Jˆ˜\˜Ú[›ÝX›ÛÚËXØ\ÙK\XÚÙ\‹\™XÛÝ™\žK^ßH‹ˆ]ZYŽ›™]×Ý

Bˆ
JNÂˆ]˜[YÙ\™XÝÜžHH›ÛÝš›Ú[Š˜[YŠNÂˆ]Z\ÜÚ[™×Ù\™XÝÜžHH›ÛÝš›Ú[Š›Z\ÜÚ[™ÈŠNÂˆ]ØÛX[\H[\Ü˜\žPØ\ÙQ\™XÝÜžJ›ÛÝ˜ÛÛ™J
JNÂˆÝŽ™œÎŽ˜Ü™X]WÙ\—Ø[
	˜[YÙ\™XÝÜžJK™^XÝ
˜Ü™X]H™XÛÝ™\žHš^\™H\™XÝÜžHŠNÂˆÝŽ™œÎŽÜš]J˜[YÙ\™XÝÜžKš›Ú[Šœ™XÛÝ™\žKÐTÑK’”ÓÓˆŠKˆžßHŠBˆ™^XÝ
Üš]H\\˜Ø\ÙH”ÓÓˆ™XÛÝ™\žHš^\™HŠNÂˆ]Ø\ÙNˆØ\ÙQš[HBˆÙ\™WÚœÛÛŽŽ™œ›ÛWÜÝŠ[˜ÛYWÜÝˆJ‹‹‹Ùš^\™\ËØÚ\ØÛÜœ™XÝ™\ÜË˜Ø\ÙKšœÛÛˆŠJBˆ™^XÝ
˜ÛÜœ™XÝ™\ÜÈš^\™H\ÈH˜[YØ\ÙHŠNÂˆ]]]\H\Ž˜]]ÛX][Û—ØÛÛ^
Ø\ÙK‹Ý\ØØ\ÙK\XÚÙ\‹\™XÛÝ™\žK˜Ø\ÙKšœÛÛˆŠNÂˆ\˜Ø\ÙWÜ]Ú[œ]HZ\ÜÚ[™×Ù\™XÝÜžK×ÜÝš[™×ÛÜÜÞJ
Kš[×ÛÝÛ™Y

NÂˆ]ÛÛ^HYÝZNŽÛÛ^Ž™Y˜][

NÂˆ]]]œ˜[YHHYœ˜[YNŽ‘œ˜[YNŽ—Û™]×ÚÚ]\Ý

NÂˆ]šY]ÜÜHYÝZNŽ™XÌŠLŒLŒ
NÂˆ]]][YHHŒÂ‚ˆ]ÛÛ˜\ˆH™[™\—ÚXY\Ü×Ø\Ùœ˜[YWØ]
ˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆ[YKˆ™XÎŽ›™]Ê
KˆšY]ÜÜˆ
NÂˆ]Ùš[HHÛXÚ×ÚXY\Ü×Ýš\ÚX›WÝ^Ø]
ˆ	˜ÛÛ^	›]]\	›]]œ˜[YK	›]][YK	ÛÛ˜\‹‘š[H‹šY]ÜÜˆ
NÂˆ]Y[HH™[™\—ÚXY\Ü×Ø\Ùœ˜[YWØ]
ˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆ[YKˆ™XÎŽ›™]Ê
KˆšY]ÜÜˆ
NÂˆ]ÛÜ[ˆHÛXÚ×ÚXY\Ü×Ýš\ÚX›WÝ^Ø]
ˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆ	›]][YKˆ	›Y[Kˆ“Ü[ˆØ\Ùx )ˆ‹ˆšY]ÜÜˆ
NÂˆØZ]Ù›Ü—ØØ\ÙWÛÜ[—Ù\™XÝÜžJ	›]]\	˜ÛÛ^
NÂˆ\ÜÙ\J\˜Ø\ÙWÛÜ[—Ù\™XÝÜžWÙ\œ›Ü‹š\×ÜÛÛYJ
JNÂˆ]\œ›Ü—Ùœ˜[YHH™[™\—ÚXY\Ü×Ø\Ùœ˜[YWØ]
ˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆ[YKˆ™XÎŽ›™]Ê
KˆšY]ÜÜˆ
NÂˆ\ÜÙ\Jˆš[™ÚXY\Ü×Ý^ÜÚ[
	™\œ›Ü—Ùœ˜[YKÛÝ[›Ý™XY\È›Û\ŽˆŠKš\×ÜÛÛYJ
Kˆ˜ÛÛ\XÝXÚÙ\ˆÚÝ[XZÙH›Û\ˆ\œ›ÜœÈš\ÚX›NˆÎßH‹ˆÛÛXÝÚXY\Ü×Ý^Ê	™\œ›Ü—Ùœ˜[YJBˆ
NÂˆ\ÜÙ\Jš[™ÚXY\Ü×Ý^ÜÚ[
	™\œ›Ü—Ùœ˜[YKØ[˜Ù[ŠKš\×ÜÛÛYJ
JNÂ‚ˆ\˜Ø\ÙWÛÜ[—Ù\™XÝÜžHH˜[YÙ\™XÝÜžK×ÜÝš[™×ÛÜÜÞJ
Kš[×ÛÝÛ™Y

NÂˆ[YH
ÏHKŒÈŒŒÂˆ]™Y›Ü™WÙÛÈH™[™\—ÚXY\Ü×Ø\Ùœ˜[YWØ]
ˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆ[YKˆ™XÎŽ›™]Ê
KˆšY]ÜÜˆ
NÂˆ]ÙÛÈHÛXÚ×ÚXY\Ü×Ýš\ÚX›WÝ^Ø]
ˆ	˜ÛÛ^	›]]\	›]]œ˜[YK	›]][YK	˜™Y›Ü™WÙÛË‘ÛÈ‹šY]ÜÜˆ
NÂˆØZ]Ù›Ü—ØØ\ÙWÛÜ[—Ù\™XÝÜžJ	›]]\	˜ÛÛ^
NÂˆ\ÜÙ\J\˜Ø\ÙWÛÜ[—Ù\™XÝÜžWÙ\œ›Ü‹š\×Û›Û™J
JNÂˆ\ÜÙ\J\˜Ø\ÙWÛÜ[—Ù[šY\Ëš]\Š
K˜[žJ
]\×Ù\™XÝÜžJ_ÂˆZ\×Ù\™XÝÜžBˆ	‰ˆ]ˆ™š[WÛ˜[YJ
Bˆš\×ÜÛÛYWØ[™
˜[Y_˜[YHOHœ™XÛÝ™\žKÐTÑK’”ÓÓˆŠBˆJJNÂˆ]™XÛÝ™\™YH™[™\—ÚXY\Ü×Ø\Ùœ˜[YWØ]
ˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆ[YH
ÈKŒÈŒŒˆ™XÎŽ›™]Ê
KˆšY]ÜÜˆ
NÂˆ]š[[˜[YHHš[™ÚXY\Ü×Ý^ÜÚ[
	œ™XÛÝ™\™Yœ™XÛÝ™\žKÐTÑK’”ÓÓˆŠBˆ™^XÝ
˜Ø\ÙHXÚÙ\ˆ\ÝÈ\\˜Ø\ÙH”ÓÓˆ^[œÚ[ÛœÈŠNÂˆ\ÜÙ\JˆYÝZNŽ”™XÝŽ™œ›ÛWÛZ[—ÜÚ^™JYÝZNŽ”ÜÌŽŽ–‘T“ËšY]ÜÜ
K˜ÛÛZ[œÊš[[˜[YJKˆœ™XÛÝ™\™YØ\ÙH[žHÝ^\Èš\ÚX›HÚ][ˆÛÛ\XÝšY]ÜÜ‚ˆ
NÂˆB‚ˆÖÝ\ÝBˆ›ˆÛÛ\XÝÙš[WÛÜ[—ØÛÛ™š\›X][Û—ÚÙY\×Û\™ÙWÝ[œØ]™YØØ\ÙWÜ™XXÚX›J
HÂˆ]\™XÝÜžHHÝŽ™[ŽŽ[\Ù\Š
Kš›Ú[Š›Ü›X]Jˆ˜\˜Ú[›ÝX›ÛÚËXÛÛ\XÝ[\™ÙK[Ü[‹XÛÛ™š\›X][Û‹^ßH‹ˆ]ZYŽ›™]×Ý

Bˆ
JNÂˆ]ØÛX[\H[\Ü˜\žPØ\ÙQ\™XÝÜžJ\™XÝÜžK˜ÛÛ™J
JNÂˆÝŽ™œÎŽ˜Ü™X]WÙ\—Ø[
	™\™XÝÜžJK™^XÝ
˜Ü™X]HÛÛ\XÝÛÛ™š\›X][Ûˆ\™XÝÜžHŠNÂˆ]Ù[XÝYÜ]H\™XÝÜžKš›Ú[ŠœÙ[XÝY˜Ø\ÙKšœÛÛˆŠNÂˆÝŽ™œÎŽÜš]Jˆ	œÙ[XÝYÜ]ˆ[˜ÛYWØž]\ÈJ‹‹‹Ùš^\™\ËØÚ\ØÛÜœ™XÝ™\ÜË˜Ø\ÙKšœÛÛˆŠKˆ
Bˆ™^XÝ
Üš]HÙ[XÝYØ\ÙHš^\™HŠNÂ‚ˆ]]]Ø\ÙNˆØ\ÙQš[HBˆÙ\™WÚœÛÛŽŽ™œ›ÛWÜÝŠ[˜ÛYWÜÝˆJ‹‹‹Ùš^\™\ËØÚ\ØÛÜœ™XÝ™\ÜË˜Ø\ÙKšœÛÛˆŠJBˆ™^XÝ
˜ÛÜœ™XÝ™\ÜÈš^\™H\ÈH˜[YØ\ÙHŠNÂˆ][]WÝ[\]HHØ\ÙK™[]Y\ÖÌK˜ÛÛ™J
NÂˆØ\ÙK™[]Y\ÈH
‹ŒLÌ
Bˆ›X\
[™^[]HÂˆYˆ]ZYŽ™œ›ÛWÝLLŽ
ŒÌÌ
È[™^\ÈLLŽ
Kˆ˜[YNˆ›Ü›X]JÛÛ\XÝÛÛ™š\›X][Ûˆ[]HÚ[™^Œ_HŠKˆ‹™[]WÝ[\]K˜ÛÛ™J
BˆJBˆ˜ÛÛXÝ

NÂˆ]ÜšYÚ[˜[ØÛÝ[HØ\ÙK™[]Y\Ë›[Š
NÂˆ]]]\H\Ž˜]]ÛX][Û—ØÛÛ^
Ø\ÙK‹Ý\ØÛÛ\XÝ[\™ÙKXXÝ]™K˜Ø\ÙKšœÛÛˆŠNÂˆ\˜Ø\ÙK™\ØÜš\[ÛˆH’ÙY\\È[œØ]™Y›ÝHYˆÜ[š[™È\ÈØ[˜Ù[Y‹š[Ê
NÂˆ\˜Ø\ÙWÜ]Ú[œ]HÙ[XÝYÜ]×ÜÝš[™×ÛÜÜÞJ
Kš[×ÛÝÛ™Y

NÂ‚ˆ]ÛÛ^HYÝZNŽÛÛ^Ž™Y˜][

NÂˆ]]]œ˜[YHHYœ˜[YNŽ‘œ˜[YNŽ—Û™]×ÚÚ]\Ý

NÂˆ]šY]ÜÜHYÝZNŽ™XÌŠLŒLŒ
NÂˆ]]][YHHŒÂˆ]ÛÛ˜\ˆH™[™\—ÚXY\Ü×Ø\Ùœ˜[YWØ]
ˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆ[YKˆ™XÎŽ›™]Ê
KˆšY]ÜÜˆ
NÂˆ]Ùš[HHÛXÚ×ÚXY\Ü×Ýš\ÚX›WÝ^Ø]
ˆ	˜ÛÛ^	›]]\	›]]œ˜[YK	›]][YK	ÛÛ˜\‹‘š[H‹šY]ÜÜˆ
NÂˆ]Y[HH™[™\—ÚXY\Ü×Ø\Ùœ˜[YWØ]
ˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆ[YKˆ™XÎŽ›™]Ê
KˆšY]ÜÜˆ
NÂˆ]ÛÜ[ˆHÛXÚ×ÚXY\Ü×Ýš\ÚX›WÝ^Ø]
ˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆ	›]][YKˆ	›Y[Kˆ“Ü[ˆØ\Ùx )ˆ‹ˆšY]ÜÜˆ
NÂˆØZ]Ù›Ü—ØØ\ÙWÛÜ[—Ù\™XÝÜžJ	›]]\	˜ÛÛ^
NÂˆ[YH
ÏHKŒÈŒŒÂˆ]XÚÙ\ˆH™[™\—ÚXY\Ü×Ø\Ùœ˜[YWØ]
ˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆ[YKˆ™XÎŽ›™]Ê
KˆšY]ÜÜˆ
NÂˆ]Ù[XÝYHÛXÚ×ÚXY\Ü×Ýš\ÚX›WÝ^Ø]
ˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆ	›]][YKˆ	œXÚÙ\‹ˆœÙ[XÝY˜Ø\ÙKšœÛÛˆ‹ˆšY]ÜÜˆ
NÂˆ]ÛÛ™š\›X][Û—ØXÝ[ÛˆHÛXÚ×ÚXY\Ü×Ýš\ÚX›WÝ^Ø]
ˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆ	›]][YKˆ	œÙ[XÝYˆ“Ü[ˆÙ[XÝYØ\ÙH‹ˆšY]ÜÜˆ
NÂˆ\ÜÙ\JX]Ú\ÈJˆ\œ[™[™×ØØ\ÙWØXÝ[Û‹ˆÛÛYJÝ\\ŽŽ”[™[™ÐØ\ÙPXÝ[ÛŽŽ“Ü[ŠBˆ
JNÂˆ[YH
ÏHKŒÈŒŒÂˆ]ÛÛ™š\›X][ÛˆH™[™\—ÚXY\Ü×Ø\Ùœ˜[YWØ]
ˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆ[YKˆ™XÎŽ›™]Ê
KˆšY]ÜÜˆ
NÂˆ›Üˆ^[ˆÂˆ“Ü[š[™ÈÜˆÜ™X][™ÈHØ\ÙH™\XÙ\ÈHÝ\œ™[Ø\ÙKˆ‹ˆ[žH[œØ]™YÚ[™Ù\ÈÚ[™HÜÝˆ‹ˆÛÛ[YHÈÜ[ˆ‹ˆØ[˜Ù[‹ˆHÂˆ]Ú[Hš[™ÚXY\Ü×Ý^ÜÚ[
	˜ÛÛ™š\›X][Û‹^
K[Ü˜\ÛÜ—Ù[ÙJÂˆ[šXÈJˆ˜ÛÛ\XÝÛÛ™š\›X][Ûˆ]\ÝÚÝÈÝ^ßNˆÎßH‹ˆÛÛXÝÚXY\Ü×Ý^Ê	˜ÛÛ™š\›X][ÛŠBˆ
BˆJNÂˆ\ÜÙ\JˆYÝZNŽ”™XÝŽ™œ›ÛWÛZ[—ÜÚ^™JYÝZNŽ”ÜÌŽŽ–‘T“ËšY]ÜÜ
K˜ÛÛZ[œÊÚ[
Kˆ˜ÛÛ\XÝÛÛ™š\›X][ÛˆÛÛ›ÛÜˆØ\›š[™ÈÝ^ßH]\Ý™[XZ[ˆ[ˆHšY]ÜÜ‚ˆ
NÂˆBˆ]ØØ[˜Ù[YHÛXÚ×ÚXY\Ü×Ýš\ÚX›WÝ^Ø]
ˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆ	›]][YKˆ	˜ÛÛ™š\›X][Û‹ˆØ[˜Ù[‹ˆšY]ÜÜˆ
NÂˆ\ÜÙ\J\œ[™[™×ØØ\ÙWØXÝ[Û‹š\×Û›Û™J
JNÂˆ\ÜÙ\Ù\HJ\˜Ø\ÙK™[]Y\Ë›[Š
KÜšYÚ[˜[ØÛÝ[
NÂˆ\ÜÙ\Ù\HJˆ\˜Ø\ÙK™\ØÜš\[Û‹ˆ’ÙY\\È[œØ]™Y›ÝHYˆÜ[š[™È\ÈØ[˜Ù[Y‚ˆ
NÂˆ\ÜÙ\Ù\HJ\˜Ø\ÙWÜ]‹Ý\ØÛÛ\XÝ[\™ÙKXXÝ]™K˜Ø\ÙKšœÛÛˆŠNÂˆ\ÜÙ\J\š\×Ý[œØ]™YØÚ[™Ù\Ê
JNÂˆ›Ü
ÛÛ™š\›X][Û—ØXÝ[ÛŠNÂˆB‚ˆÖÝ\ÝBˆÖÚYÛ›Ü™HH›ÜZ[ˆš[K[Y[HØY[™š\œÝÛÛ\]Hœ˜[YHÙˆHÙ[™\˜]YLÈÈ[HØ\ÙH—Bˆ›ˆš[WÛY[WÛÜ[œ×Ø[™Ü™[™\œ×ÌL×Ù[]WÌ[WÛ[š×ØØ\ÙJ
HÂˆ]Ø\ÙWÙ\™XÝÜžHHÝŽ™[ŽŽ[\Ù\Š
Kš›Ú[Š›Ü›X]Jˆ˜\˜Ú[›ÝX›ÛÚËYš[K[Ü[‹[Z[[Û‹^ßH‹ˆ]ZYŽ›™]×Ý

Bˆ
JNÂˆÝŽ™œÎŽ˜Ü™X]WÙ\—Ø[
	˜Ø\ÙWÙ\™XÝÜžJK™^XÝ
˜Ü™X]H\ÛÛ]YØ\ÙK[Ü[ˆ\™XÝÜžHŠNÂˆ]ØÛX[\H[\Ü˜\žPØ\ÙQ\™XÝÜžJØ\ÙWÙ\™XÝÜžK˜ÛÛ™J
JNÂˆ]Ø\ÙWÜ]HØ\ÙWÙ\™XÝÜžKš›Ú[ŠœÝ™\ÜË˜Ø\ÙKšœÛÛˆŠNÂˆ]Ý™\Ü×ØØ\ÙHHÞ[]X×ÌL×Ù[]WÌ[WÛ[š×ØØ\ÙJ
NÂˆ]Ù\šX[^™YHÙ\™WÚœÛÛŽŽ×Ý™XÊ	œÝ™\Ü×ØØ\ÙJK™^XÝ
œÝ™\ÜÈØ\ÙHÙ\šX[^™\ÈŠNÂˆ]š^\™WØž]\ÈHÙ\šX[^™Y›[Š
NÂˆ]š^\™WÜÚLMˆHÝ\\ŽŽœÚLM—Ú^
	œÙ\šX[^™Y
NÂˆÝŽ™œÎŽÜš]J	˜Ø\ÙWÜ]	œÙ\šX[^™Y
K™^XÝ
Üš]HÙ[™\˜]YÝ™\ÜÈØ\ÙHŠNÂˆ›Ü
Ù\šX[^™Y
NÂˆ›Ü
Ý™\Ü×ØØ\ÙJNÂ‚ˆ][š]X[ØØ\ÙNˆØ\ÙQš[HBˆÙ\™WÚœÛÛŽŽ™œ›ÛWÜÝŠ[˜ÛYWÜÝˆJ‹‹‹Ùš^\™\ËØÚ\ØÛÜœ™XÝ™\ÜË˜Ø\ÙKšœÛÛˆŠJBˆ™^XÝ
˜ÛÜœ™XÝ™\ÜÈš^\™H\ÈH˜[YØ\ÙHŠNÂˆ]]]\Bˆ\Ž˜]]ÛX][Û—ØÛÛ^
[š]X[ØØ\ÙK‹Ý\Ùš[K[Ü[‹[Z[[Û‹\Ý\˜Ø\ÙKšœÛÛˆŠNÂˆ\˜Ø\ÙWÜ]Ú[œ]HØ\ÙWÜ]×ÜÝš[™×ÛÜÜÞJ
Kš[×ÛÝÛ™Y

NÂˆ]ÛÛ^HYÝZNŽÛÛ^Ž™Y˜][

NÂˆ]]]œ˜[YHHYœ˜[YNŽ‘œ˜[YNŽ—Û™]×ÚÚ]\Ý

NÂˆ]]][YHHŒÂˆ]šY]ÜÜHYÝZNŽ™XÌŠLŒLŒ
NÂˆ]ÛÛ˜\ˆH™[™\—ÚXY\Ü×Ø\Ùœ˜[YWØ]
ˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆ[YKˆ™XÎŽ›™]Ê
KˆšY]ÜÜˆ
NÂˆ]Ùš[HHÛXÚ×ÚXY\Ü×Ýš\ÚX›WÝ^Ø]
ˆ	˜ÛÛ^	›]]\	›]]œ˜[YK	›]][YK	ÛÛ˜\‹‘š[H‹šY]ÜÜˆ
NÂˆ]Y[HH™[™\—ÚXY\Ü×Ø\Ùœ˜[YWØ]
ˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆ[YKˆ™XÎŽ›™]Ê
KˆšY]ÜÜˆ
NÂˆ]ÛÜ[ˆHÛXÚ×ÚXY\Ü×Ýš\ÚX›WÝ^Ø]
ˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆ	›]][YKˆ	›Y[Kˆ“Ü[ˆØ\Ùx )ˆ‹ˆšY]ÜÜˆ
NÂˆØZ]Ù›Ü—ØØ\ÙWÛÜ[—Ù\™XÝÜžJ	›]]\	˜ÛÛ^
NÂˆ[YH
ÏHKŒÈŒŒÂˆ]XÚÙ\ˆH™[™\—ÚXY\Ü×Ø\Ùœ˜[YWØ]
ˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆ[YKˆ™XÎŽ›™]Ê
KˆšY]ÜÜˆ
NÂˆ]Ù[XÝYHÛXÚ×ÚXY\Ü×Ýš\ÚX›WÝ^Ø]
ˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆ	›]][YKˆ	œXÚÙ\‹ˆœÝ™\ÜË˜Ø\ÙKšœÛÛˆ‹ˆšY]ÜÜˆ
NÂˆ]ØYÜÝ\YHÝŽ[YNŽ’[œÝ[Ž››ÝÊ
NÂˆ]ÛØYHÛXÚ×ÚXY\Ü×Ýš\ÚX›WÝ^Ø]
ˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆ	›]][YKˆ	œÙ[XÝYˆ“Ü[ˆÙ[XÝYØ\ÙH‹ˆšY]ÜÜˆ
NÂˆ\ÜÙ\J\˜Ø\ÙWÛØYÝÛÜšÙ\‹š\×ÜÛÛYJ
JNÂˆ[YH
ÏHKŒÈŒŒÂˆ]ØY[™×Ùœ˜[YHH™[™\—ÚXY\Ü×Ø\Ùœ˜[YWØ]
ˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆ[YKˆ™XÎŽ›™]Ê
KˆšY]ÜÜˆ
NÂˆ]ØY[™×Ùœ˜[YWÛ\ÈHØYÜÝ\Y™[\ÙY

K˜\×ÛZ[\Ê
NÂˆ\ÜÙ\Jˆš[™ÚXY\Ü×Ý^ÜÚ[
	›ØY[™×Ùœ˜[YK“Ü[š[™ÈØ\ÙHŠKš\×ÜÛÛYJ
Kˆ›\™ÙKXØ\ÙHØY[™Èœ˜[YNˆÎßH‹ˆÛÛXÝÚXY\Ü×Ý^Ê	›ØY[™×Ùœ˜[YJBˆ
NÂˆ\ÜÙ\JˆØY[™×Ùœ˜[YWÛ\ÈWÌˆ›ØY[™Èœ˜[YHÛÚÈÛØY[™×Ùœ˜[YWÛ\ßH\È‚ˆ
NÂˆ]]]ØY[™×ÝZWÙœ˜[Y\ÈH]\Ú^™NÂˆ]]]X^ÛØY[™×ÝZWÙœ˜[YWÛœÈHØYÜÝ\Y™[\ÙY

K˜\×Û˜[›ÜÊ
NÂ‚ˆ]XY[™HHÝŽ[YNŽ’[œÝ[Ž››ÝÊ
H
ÈÝŽ[YNŽ‘\˜][ÛŽŽ™œ›ÛWÜÙXÜÊN
NÂˆÚ[H\˜Ø\ÙWÛØYÝÛÜšÙ\‹š\×ÜÛÛYJ
H	‰ˆÝŽ[YNŽ’[œÝ[Ž››ÝÊ
HXY[™HÂˆÝŽ™XYŽœÛY\
ÝŽ[YNŽ‘\˜][ÛŽŽ™œ›ÛWÛZ[\ÊJJNÂˆ[YH
ÏHKŒÈŒŒÂˆ]œ˜[YWÜÝ\YHÝŽ[YNŽ’[œÝ[Ž››ÝÊ
NÂˆ]ØY[™×ÜÚ\\ÈH™[™\—ÚXY\Ü×Ø\Ùœ˜[YWØ]
ˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆ[YKˆ™XÎŽ›™]Ê
KˆšY]ÜÜˆ
NÂˆYˆ\˜Ø\ÙWÛØYÝÛÜšÙ\‹š\×ÜÛÛYJ
HÂˆ]œ˜[YWÛœÈHœ˜[YWÜÝ\Y™[\ÙY

K˜\×Û˜[›ÜÊ
NÂˆX^ÛØY[™×ÝZWÙœ˜[YWÛœÈHX^ÛØY[™×ÝZWÙœ˜[YWÛœË›X^
œ˜[YWÛœÊNÂˆØY[™×ÝZWÙœ˜[Y\È
ÏHNÂˆ\ÜÙ\Jˆš[™ÚXY\Ü×Ý^ÜÚ[
	›ØY[™×ÜÚ\\Ë“Ü[š[™ÈØ\ÙHŠKš\×ÜÛÛYJ
Kˆ›ØY[™ÈÝ™\›^H™[XZ[œÈš\ÚX›HÚ[HØ\ÙHÛÜšÙ\ˆ[œÎˆÎßH‹ˆÛÛXÝÚXY\Ü×Ý^Ê	›ØY[™×ÜÚ\\ÊBˆ
NÂˆBˆBˆ\ÜÙ\Jˆ\˜Ø\ÙWÛØYÝÛÜšÙ\‹š\×Û›Û™J
Kˆ›Z[[Û‹[[šÈØY[YYÝ]‚ˆ
NÂˆ\ÜÙ\Ù\HJ\œÝ]\ËÐTÑHÐQQŠNÂˆ\ÜÙ\Ù\HJ\˜Ø\ÙK™[]Y\Ë›[Š
KLÌ
NÂˆ\ÜÙ\Ù\HJ\˜Ø\ÙK›[šÜË›[Š
KWÌÌ
NÂˆ\ÜÙ\Ù\HJ\˜Ø\ÙWÜ]Ø\ÙWÜ]×ÜÝš[™×ÛÜÜÞJ
Kš[×ÛÝÛ™Y

JNÂˆ\ÜÙ\JˆØY[™×ÝZWÙœ˜[Y\ÈH‹ˆ›ØY[™ÈRH™[™\™YÛØY[™×ÝZWÙœ˜[Y\ßHœ˜[Y\ÈÚ[HHØ\ÙHØ\È™Z[™È\œÙY‚ˆ
NÂˆ\ÜÙ\JˆX^ÛØY[™×ÝZWÙœ˜[YWÛœÈM—ÍÌÌˆœÛÝÙ\ÝØY[™È\]HÛÚÈÎ‹ŒßH\È‹ˆX^ÛØY[™×ÝZWÙœ˜[YWÛœÈ\ÈÈWÌÌŒˆ
NÂˆ[YH
ÏHKŒÈŒŒÂˆ]š\œÝØØ[˜\×ÜÝ\YHÝŽ[YNŽ’[œÝ[Ž››ÝÊ
NÂˆ]š\œÝØØ[˜\×ÜÚ\\ÈH™[™\—ÚXY\Ü×Ø\Ùœ˜[YWØ]
ˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆ[YKˆ™XÎŽ›™]Ê
KˆšY]ÜÜˆ
NÂˆ]š\œÝØØ[˜\×ÛœÈHš\œÝØØ[˜\×ÜÝ\Y™[\ÙY

K˜\×Û˜[›ÜÊ
NÂˆ\ÜÙ\Jš[™ÚXY\Ü×Ý^ÜÚ[
	™š\œÝØØ[˜\×ÜÚ\\Ë‘š[HŠKš\×ÜÛÛYJ
JNÂˆ]Ù[ÛY]žWÝØZ]ÜÝ\YHÝŽ[YNŽ’[œÝ[Ž››ÝÊ
NÂˆ]Ù[ÛY]žWÙXY[™HHÙ[ÛY]žWÝØZ]ÜÝ\Y
ÈÝŽ[YNŽ‘\˜][ÛŽŽ™œ›ÛWÜÙXÜÊJNÂˆ]]]š\œÝØÛÛ\]WÙœ˜[YWÛœÈH›Û™NÂˆ]]]ÛÛ\]WÝ^ÈH™XÎŽ›™]Ê
NÂˆ]š\œÝØØ[˜\×Ý^ÈHÛÛXÝÚXY\Ü×Ý^Ê	™š\œÝØØ[˜\×ÜÚ\\ÊNÂˆYˆš\œÝØØ[˜\×Ý^Âˆš]\Š
Bˆ˜[žJ^^œÝ\×ÝÚ]
‘S”ÑHÕ‘T•’QUÈ0­ÈŠJBˆÂˆš\œÝØÛÛ\]WÙœ˜[YWÛœÈHÛÛYJš\œÝØØ[˜\×ÛœÊNÂˆÛÛ\]WÝ^ÈHš\œÝØØ[˜\×Ý^ÎÂˆBˆÚ[Hš\œÝØÛÛ\]WÙœ˜[YWÛœËš\×Û›Û™J
HÂˆ\ÜÙ\JˆÝŽ[YNŽ’[œÝ[Ž››ÝÊ
HÙ[ÛY]žWÙXY[™Kˆ™[œÙHÙ[ÛY]žHÛÜšÙ\ˆÛÛ\]\ÈÚ][ˆš]™HÙXÛÛ™È‚ˆ
NÂˆÝŽ™XYŽœÛY\
ÝŽ[YNŽ‘\˜][ÛŽŽ™œ›ÛWÛZ[\ÊJJNÂˆ[YH
ÏHKŒÈŒŒÂˆ]™[™\—ÜÝ\YHÝŽ[YNŽ’[œÝ[Ž››ÝÊ
NÂˆ]Ú\\ÈH™[™\—ÚXY\Ü×Ø\Ùœ˜[YWØ]
ˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆ[YKˆ™XÎŽ›™]Ê
KˆšY]ÜÜˆ
NÂˆ]™[™\—Ý[YHH™[™\—ÜÝ\Y™[\ÙY

K˜\×Û˜[›ÜÊ
NÂˆÛÛ\]WÝ^ÈHÛÛXÝÚXY\Ü×Ý^Ê	œÚ\\ÊNÂˆYˆÛÛ\]WÝ^Âˆš]\Š
Bˆ˜[žJ^^œÝ\×ÝÚ]
‘S”ÑHÕ‘T•’QUÈ0­ÈŠJBˆÂˆš\œÝØÛÛ\]WÙœ˜[YWÛœÈHÛÛYJ™[™\—Ý[YJNÂˆBˆBˆ]Ù[ÛY]žWÝØZ]Û\ÈHÙ[ÛY]žWÝØZ]ÜÝ\Y™[\ÙY

K˜\×ÛZ[\Ê
NÂˆ]ÛÛ\]WÙœ˜[YWÛœÈHš\œÝØÛÛ\]WÙœ˜[YWÛœË™^XÝ
›Ý™\šY]Èœ˜[YH\È™[™\™YŠNÂˆ\ÜÙ\JˆÛÛ\]WÙœ˜[YWÛœÈM—ÍÌÌˆ™š\œÝ[œÙHÝ™\šY]Èœ˜[YHÛÚÈØÛÛ\]WÙœ˜[YWÛœßHœÈ
\™Ù]ˆM‹È\ÊH‚ˆ
NÂˆ\ÜÙ\JˆÛÛ\]WÝ^Âˆš]\Š
Bˆ˜[žJ^^œÝ\×ÝÚ]
‘S”ÑHÕ‘T•’QUÈ0­ÈŠJKˆ›\™ÙHš\ÚX›H[]HÙ]ÈÚÝ[™[™\ˆZ\ˆÛÛ™[œÙYÝ™\šY]ÎˆØÛÛ\]WÝ^ÎßH‚ˆ
NÂˆ]ÛÛ[][š]WØ[˜[\Ú\×ÜÝ\YHÝŽ[YNŽ’[œÝ[Ž››ÝÊ
NÂˆ\œÝ\ØÛÛ[][š]WØ[˜[\Ú\Ê	˜ÛÛ^
NÂˆ]ÛÛ[][š]WØ[˜[\Ú\×ÙXY[™HBˆÛÛ[][š]WØ[˜[\Ú\×ÜÝ\Y
ÈÝŽ[YNŽ‘\˜][ÛŽŽ™œ›ÛWÜÙXÜÊŒ
NÂˆÚ[H\˜ÛÛ[][š]WØ[˜[\Ú\×ÝÛÜšÙ\‹š\×ÜÛÛYJ
Bˆ	‰ˆÝŽ[YNŽ’[œÝ[Ž››ÝÊ
HÛÛ[][š]WØ[˜[\Ú\×ÙXY[™BˆÂˆ\œÛØÛÛ[][š]WØ[˜[\Ú\×ÝÛÜšÙ\Š	˜ÛÛ^
NÂˆÝŽ™XYŽœÛY\
ÝŽ[YNŽ‘\˜][ÛŽŽ™œ›ÛWÛZ[\ÊJJNÂˆBˆ\ÜÙ\Jˆ\˜ÛÛ[][š]WØ[˜[\Ú\×ÝÛÜšÙ\‹š\×Û›Û™J
Kˆ˜HØYYZ[[Û‹[[šÈØ\ÙH™XXÚ\È›ÙXÝ[ÛˆÛÛ[][š]H[˜[\Ú\ÈÚ][ˆŒÙXÛÛ™È‚ˆ
NÂˆ][˜[\Ú\ÈH\ˆ˜ÛÛ[][š]WØ[˜[\Ú\Âˆ˜\×Ü™YŠ
Bˆ™^XÝ
›ØYYØ\ÙHX›\Ú\ÈÛÛ[][š]H[˜[\Ú\ÈŠNÂˆ\ÜÙ\Ù\HJˆ[˜[\Ú\Ë™Ü›Ý\Ëš]\Š
K›X\
™XÎŽ›[ŠKœÝ[NŽ\Ú^™OŠ
KˆLÌˆH[˜[^™Y][ÝY[XØÛÝ[È›Üˆ]™\žHØYY[]H‚ˆ
NÂˆ\ÜÙ\Ù\HJˆ[˜[\Ú\ËšY\˜\˜ÚWÚ[\›˜[Ý›Û[Y\Ë›[Š
Kˆ[˜[\Ú\ËšY\˜\˜ÚWÛ]™[Ë›[Š
Bˆ
NÂˆ]Y\˜\˜ÚWÛ]™[ÈH[˜[\Ú\ËšY\˜\˜ÚWÛ]™[Ë›[Š
NÂˆ]˜\ÙWØÛÛ[][š]WØÛÝ[H[˜[\Ú\Ë™Ü›Ý\Ë›[Š
NÂˆ]ÜÛÙÞWÞ›ÛÛHHÝ\\ŽŽ™[œÙWÝÜÛÙÞWØÛØ\œÙ\ÝÛÝ™\šY]×Þ›ÛÛJY\˜\˜ÚWÛ]™[ÊNÂˆ\˜Ú\Þ›ÛÛHHÜÛÙÞWÞ›ÛÛNÂˆ[YH
ÏHKŒÈŒŒÂˆ]ÜÛÙÞWÜÝ\YHÝŽ[YNŽ’[œÝ[Ž››ÝÊ
NÂˆ]ÜÛÙÞWÜÚ\\ÈH™[™\—ÚXY\Ü×Ø\Ùœ˜[YWØ]
ˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆ[YKˆ™XÎŽ›™]Ê
KˆšY]ÜÜˆ
NÂˆ]ÜÛÙÞWÙœ˜[YWÛœÈHÜÛÙÞWÜÝ\Y™[\ÙY

K˜\×Û˜[›ÜÊ
NÂˆ]ÜÛÙÞWÝ^ÈHÛÛXÝÚXY\Ü×Ý^Ê	ÜÛÙÞWÜÚ\\ÊNÂˆ\ÜÙ\JˆÜÛÙÞWÝ^Âˆš]\Š
Bˆ˜[žJ^^œÝ\×ÝÚ]
•ÔÓÑÖHÔT0­ÈŠJKˆHš[H8¡¤ˆÜ[ˆØ\ÙH™XXÚ\ÈH›ÙXÝ[ÛˆÜÛÙÞHÜ˜\ˆÝÜÛÙÞWÝ^ÎßH‚ˆ
NÂˆ\ÜÙ\JˆÜÛÙÞWÝ^Âˆš]\Š
Bˆ˜[žJ^^œÝ\×ÝÚ]
‘ÔTÑ0­ÈŠJKˆHØYYÜÛÙÞHÜ˜\\ØÛÜÙ\È]ÈY\˜\˜ÚHÑ‚ˆ
NÂˆ\ÜÙ\JˆÜÛÙÞWÙœ˜[YWÛœÈM—ÍÌÌˆ™š\œÝÜÛÙÞHœ˜[YHÛÚÈÎ‹ŒßH\È‹ˆÜÛÙÞWÙœ˜[YWÛœÈ\ÈÈWÌÌŒˆ
NÂˆš[ˆJˆ‘’SWÓÔS—ÓRSSÓˆÚY^ßHZYÚ^ßHž]\Ï^Ùš^\™WØž]\ßHÚLM^Ùš^\™WÜÚLMŸH[]Y\ÏLL[šÜÏLLØYÛ\Ï^ßHØY[™×Ùœ˜[YWÛ\Ï^ÛØY[™×Ùœ˜[YWÛ\ßHØY[™×ÝZWÙœ˜[Y\Ï^ÛØY[™×ÝZWÙœ˜[Y\ßHX^ÛØY[™×ÝZWÙœ˜[YWÛœÏ^ÛX^ÛØY[™×ÝZWÙœ˜[YWÛœßHš\œÝØØ[˜\×ÛœÏ^Ùš\œÝØØ[˜\×ÛœßHÙ[ÛY]žWÝØZ]Û\Ï^ÙÙ[ÛY]žWÝØZ]Û\ßHš\œÝØÛÛ\]WÙœ˜[YWÛœÏ^ØÛÛ\]WÙœ˜[YWÛœßHÛÛ[][š]WØ[˜[\Ú\×Û\Ï^ßHY\˜\˜ÚWÛ]™[Ï^ßH˜\ÙWØÛÛ[][š]Y\Ï^ßHÜÛÙÞWÙœ˜[YWÛ\Ï^Î‹ŒßH‹ˆšY]ÜÜžˆšY]ÜÜžKˆØYÜÝ\Y™[\ÙY

K˜\×ÛZ[\Ê
KˆÛÛ[][š]WØ[˜[\Ú\×ÜÝ\Y™[\ÙY

K˜\×ÛZ[\Ê
KˆY\˜\˜ÚWÛ]™[Ëˆ˜\ÙWØÛÛ[][š]WØÛÝ[ˆÜÛÙÞWÙœ˜[YWÛœÈ\ÈÈWÌÌŒˆ
NÂˆ›Ü
\
NÂˆB‚ˆÖÝ\ÝBˆÖÚYÛ›Ü™HH›ÜZ[ˆØ[˜Ù[][ÛˆÝ™\ÜÈ›ÜˆHÙ[™\˜]YLÈÈ[HØ\ÙHØY—Bˆ›ˆš[WÛY[WØØ[˜Ù[×ÌL×Ù[]WÌ[WÛ[š×ØØ\ÙWÛØY

HÂˆ]Ø\ÙWÙ\™XÝÜžHHÝŽ™[ŽŽ[\Ù\Š
Kš›Ú[Š›Ü›X]Jˆ˜\˜Ú[›ÝX›ÛÚËYš[K[Ü[‹XØ[˜Ù[[Z[[Û‹^ßH‹ˆ]ZYŽ›™]×Ý

Bˆ
JNÂˆÝŽ™œÎŽ˜Ü™X]WÙ\—Ø[
	˜Ø\ÙWÙ\™XÝÜžJK™^XÝ
˜Ü™X]H\ÛÛ]YØ\ÙK[Ü[ˆ\™XÝÜžHŠNÂˆ]ØÛX[\H[\Ü˜\žPØ\ÙQ\™XÝÜžJØ\ÙWÙ\™XÝÜžK˜ÛÛ™J
JNÂˆ]Ø\ÙWÜ]HØ\ÙWÙ\™XÝÜžKš›Ú[ŠœÝ™\ÜË˜Ø\ÙKšœÛÛˆŠNÂˆ]Ý™\Ü×ØØ\ÙHHÞ[]X×ÌL×Ù[]WÌ[WÛ[š×ØØ\ÙJ
NÂˆ]Ù\šX[^™YHÙ\™WÚœÛÛŽŽ×Ý™XÊ	œÝ™\Ü×ØØ\ÙJK™^XÝ
œÝ™\ÜÈØ\ÙHÙ\šX[^™\ÈŠNÂˆ]š^\™WØž]\ÈHÙ\šX[^™Y›[Š
NÂˆÝŽ™œÎŽÜš]J	˜Ø\ÙWÜ]	œÙ\šX[^™Y
K™^XÝ
Üš]HÙ[™\˜]YÝ™\ÜÈØ\ÙHŠNÂˆ›Ü
Ù\šX[^™Y
NÂˆ›Ü
Ý™\Ü×ØØ\ÙJNÂ‚ˆ][š]X[ØØ\ÙNˆØ\ÙQš[HBˆÙ\™WÚœÛÛŽŽ™œ›ÛWÜÝŠ[˜ÛYWÜÝˆJ‹‹‹Ùš^\™\ËØÚ\ØÛÜœ™XÝ™\ÜË˜Ø\ÙKšœÛÛˆŠJBˆ™^XÝ
˜ÛÜœ™XÝ™\ÜÈš^\™H\ÈH˜[YØ\ÙHŠNÂˆ]XÝ]™WÝ]HH[š]X[ØØ\ÙK]K˜ÛÛ™J
NÂˆ]™\XÙ[Y[Ý]HH[š]X[ØØ\ÙK]K˜ÛÛ™J
NÂˆ]XÝ]™WÜ]H‹Ý\Ùš[K[Ü[‹XØ[˜Ù[[Z[[Û‹\Ý\˜Ø\ÙKšœÛÛˆŽÂˆ]™\XÙ[Y[Ü]HØ\ÙWÙ\™XÝÜžKš›Ú[Šœ™\XÙ[Y[˜Ø\ÙKšœÛÛˆŠNÂˆÝŽ™œÎŽÜš]Jˆ	œ™\XÙ[Y[Ü]ˆÙ\™WÚœÛÛŽŽ×Ý™XÊ	š[š]X[ØØ\ÙJK™^XÝ
œ™\XÙ[Y[Ø\ÙHÙ\šX[^™\ÈŠKˆ
Bˆ™^XÝ
Üš]H™\XÙ[Y[Ø\ÙHŠNÂˆ]]]\H\Ž˜]]ÛX][Û—ØÛÛ^
[š]X[ØØ\ÙKXÝ]™WÜ]
NÂˆ\˜Ø\ÙWÜ]Ú[œ]HØ\ÙWÜ]×ÜÝš[™×ÛÜÜÞJ
Kš[×ÛÝÛ™Y

NÂ‚ˆ]ÛÛ^HYÝZNŽÛÛ^Ž™Y˜][

NÂˆ]]]œ˜[YHHYœ˜[YNŽ‘œ˜[YNŽ—Û™]×ÚÚ]\Ý

NÂˆ]]][YHHŒÂˆ]šY]ÜÜHYÝZNŽ™XÌŠLŒLŒ
NÂˆ]ÛÛ˜\ˆH™[™\—ÚXY\Ü×Ø\Ùœ˜[YWØ]
ˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆ[YKˆ™XÎŽ›™]Ê
KˆšY]ÜÜˆ
NÂˆ]Ùš[HHÛXÚ×ÚXY\Ü×Ýš\ÚX›WÝ^Ø]
ˆ	˜ÛÛ^	›]]\	›]]œ˜[YK	›]][YK	ÛÛ˜\‹‘š[H‹šY]ÜÜˆ
NÂˆ]Y[HH™[™\—ÚXY\Ü×Ø\Ùœ˜[YWØ]
ˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆ[YKˆ™XÎŽ›™]Ê
KˆšY]ÜÜˆ
NÂˆ]ÛÜ[ˆHÛXÚ×ÚXY\Ü×Ýš\ÚX›WÝ^Ø]
ˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆ	›]][YKˆ	›Y[Kˆ“Ü[ˆØ\Ùx )ˆ‹ˆšY]ÜÜˆ
NÂˆØZ]Ù›Ü—ØØ\ÙWÛÜ[—Ù\™XÝÜžJ	›]]\	˜ÛÛ^
NÂˆ[YH
ÏHKŒÈŒŒÂˆ]XÚÙ\ˆH™[™\—ÚXY\Ü×Ø\Ùœ˜[YWØ]
ˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆ[YKˆ™XÎŽ›™]Ê
KˆšY]ÜÜˆ
NÂˆ]Ù[XÝYHÛXÚ×ÚXY\Ü×Ýš\ÚX›WÝ^Ø]
ˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆ	›]][YKˆ	œXÚÙ\‹ˆœÝ™\ÜË˜Ø\ÙKšœÛÛˆ‹ˆšY]ÜÜˆ
NÂˆ]ÛØYHÛXÚ×ÚXY\Ü×Ýš\ÚX›WÝ^Ø]
ˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆ	›]][YKˆ	œÙ[XÝYˆ“Ü[ˆÙ[XÝYØ\ÙH‹ˆšY]ÜÜˆ
NÂˆ\ÜÙ\J\˜Ø\ÙWÛØYÝÛÜšÙ\‹š\×ÜÛÛYJ
JNÂˆ]ÛÜšÙ\—Ü›ÙÜ™\ÜÈH\ˆ˜Ø\ÙWÛØYÜ›ÙÜ™\ÜÂˆ˜\×Ü™YŠ
Bˆ™^XÝ
˜Ø\ÙHØY^ÜÙ\È›ÙÜ™\ÜÈ›ÜˆØ[˜Ù[][ÛˆŠBˆ˜ÛÛ™J
NÂˆ]ÛÜšÙ\—ØØ[˜Ù[][ÛˆH\ˆ˜Ø\ÙWÛØYØØ[˜Ù[][Û‚ˆ˜\×Ü™YŠ
Bˆ™^XÝ
˜Ø\ÙHØY^ÜÙ\ÈHØ[˜Ù[][ÛˆÚÙ[ˆŠBˆ˜ÛÛ™J
NÂˆ]ØY[™ÈH™[™\—ÚXY\Ü×Ø\Ùœ˜[YWØ]
ˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆ[YKˆ™XÎŽ›™]Ê
KˆšY]ÜÜˆ
NÂˆ\ÜÙ\Jš[™ÚXY\Ü×Ý^ÜÚ[
	›ØY[™ËØ[˜Ù[Ü[š[™ÈØ\ÙHŠKš\×ÜÛÛYJ
JNÂˆ]Ø[˜Ù[ÜÝ\YHÝŽ[YNŽ’[œÝ[Ž››ÝÊ
NÂˆ]ØØ[˜Ù[YHÛXÚ×ÚXY\Ü×Ýš\ÚX›WÝ^Ø]
ˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆ	›]][YKˆ	›ØY[™ËˆØ[˜Ù[Ü[š[™ÈØ\ÙH‹ˆšY]ÜÜˆ
NÂˆ\ÜÙ\J\˜Ø\ÙWÛØYÝÛÜšÙ\‹š\×Û›Û™J
JNÂˆ\ÜÙ\Ù\HJ\˜Ø\ÙWÜ]Ú[œ]XÝ]™WÜ]
NÂˆ\ÜÙ\Ù\HJ\œÝ]\ËÐTÑHÔSˆÐSÑSQ0­ÈÕT”‘S•ÐTÑHÑTŠNÂˆ\ÜÙ\JÛÜšÙ\—ØØ[˜Ù[][Û‹›ØY
Ý\\ŽŽ“Ü™\š[™ÎŽXÜ]Z\™JJNÂˆ\˜Ø\ÙWÜ]Ú[œ]H™\XÙ[Y[Ü]×ÜÝš[™×ÛÜÜÞJ
Kš[×ÛÝÛ™Y

NÂˆ\›ØY

NÂˆ\ÜÙ\Jˆ\˜Ø\ÙWÛØYÝÛÜšÙ\‹š\×ÜÛÛYJ
Kˆ˜H™\XÙ[Y[ØYÝ\ÈÚ[HHØ[˜Ù[YZ[[Û‹\™XÛÜ™ÛÜšÙ\ˆ\ÈÚ[™[™ÈÝÛˆ‚ˆ
NÂˆ]Ø[˜Ù[][Û—ÙXY[™HHÝŽ[YNŽ’[œÝ[Ž››ÝÊ
H
ÈÝŽ[YNŽ‘\˜][ÛŽŽ™œ›ÛWÜÙXÜÊL
NÂˆÚ[HÛÜšÙ\—Ü›ÙÜ™\ÜË›ØY
Ý\\ŽŽ“Ü™\š[™ÎŽXÜ]Z\™JHOHÂˆ	‰ˆÝŽ[YNŽ’[œÝ[Ž››ÝÊ
HØ[˜Ù[][Û—ÙXY[™BˆÂˆÝŽ™XYŽœÛY\
ÝŽ[YNŽ‘\˜][ÛŽŽ™œ›ÛWÛZ[\ÊJJNÂˆBˆ]Ø[˜Ù[][Û—Û\ÈHØ[˜Ù[ÜÝ\Y™[\ÙY

K˜\×ÛZ[\Ê
NÂˆ\ÜÙ\Ù\HJˆÛÜšÙ\—Ü›ÙÜ™\ÜË›ØY
Ý\\ŽŽ“Ü™\š[™ÎŽXÜ]Z\™JKˆËˆH˜XÚÙÜ›Ý[™™XY\ˆØœÙ\™\ÈØ[˜Ù[][Ûˆ[œÝXYÙˆ\œÚ[™ÈH[\™H\™ÙHØ\ÙH‚ˆ
NÂˆ\ÜÙ\Ù\HJ\˜Ø\ÙK]KXÝ]™WÝ]JNÂˆ\ÜÙ\Ù\HJ\˜Ø\ÙK™[]Y\Ë›[Š
K
NÂˆ\ÜÙ\Ù\HJ\˜Ø\ÙK›[šÜË›[Š
K
NÂˆ\ÜÙ\Ù\HJ\˜Ø\ÙWÜ]XÝ]™WÜ]
NÂˆØZ]Ù›Ü—ØØ\ÙWÛØY
	›]]\	˜ÛÛ^
NÂˆ\ÜÙ\Ù\HJ\œÝ]\ËÐTÑHÐQQŠNÂˆ\ÜÙ\Ù\HJ\˜Ø\ÙK]K™\XÙ[Y[Ý]JNÂˆ\ÜÙ\Ù\HJ\˜Ø\ÙK™[]Y\Ë›[Š
K
NÂˆ\ÜÙ\Ù\HJ\˜Ø\ÙK›[šÜË›[Š
K
NÂˆ\ÜÙ\Ù\HJ\˜Ø\ÙWÜ]™\XÙ[Y[Ü]×ÜÝš[™×ÛÜÜÞJ
JNÂˆš[ˆJˆ‘’SWÓÔS—ÐÐSÑSÓRSSÓˆž]\Ï^Ùš^\™WØž]\ßH[]Y\ÏLL[šÜÏLLØ[˜Ù[][Û—Û\Ï^ØØ[˜Ù[][Û—Û\ßHÛÜšÙ\—ÜÝYÙO^ßH™\XÙ[Y[ÛØY\ÝXØÙ\ÜÈ™\XÙ[Y[Ù[]Y\Ï^ßH™\XÙ[Y[Û[šÜÏ^ßH‹ˆÛÜšÙ\—Ü›ÙÜ™\ÜË›ØY
Ý\\ŽŽ“Ü™\š[™ÎŽXÜ]Z\™JKˆ\˜Ø\ÙK™[]Y\Ë›[Š
Kˆ\˜Ø\ÙK›[šÜË›[Š
Kˆ
NÂˆ›Ü
\
NÂˆB‚ˆÖÝ\ÝBˆ›ˆÛÛ›™XÝ[Ûœ×ÛÝ™\šY]×Ýš\X[^™\×ÜZ\œ×Ø[™ÛÜ[œ×ÜZ\—Ü™XÛÜ™Ê
HÂˆ]]]Ø\ÙNˆØ\ÙQš[HBˆÙ\™WÚœÛÛŽŽ™œ›ÛWÜÝŠ[˜ÛYWÜÝˆJ‹‹‹Ùš^\™\ËØÚ\ØÛÜœ™XÝ™\ÜË˜Ø\ÙKšœÛÛˆŠJBˆ™^XÝ
˜ÛÜœ™XÝ™\ÜÈš^\™H\œÙ\ÈŠNÂˆ][]WÝ[\]HHØ\ÙK™[]Y\ÖÌK˜ÛÛ™J
NÂˆ][š×Ý[\]HHØ\ÙK›[šÜÖÌK˜ÛÛ™J
NÂˆØ\ÙK™[]Y\ÈH
‹ŒLÌ
Bˆ›X\
[™^[]HÂˆYˆ]ZYŽ™œ›ÛWÝLLŽ
LŒÌ
È[™^\ÈLLŽ
Kˆ˜[YNˆ›Ü›X]J”Ý™\ÜÈ[]HÚ[™^Œ_HŠKˆ‹™[]WÝ[\]K˜ÛÛ™J
BˆJBˆ˜ÛÛXÝ

NÂˆØ\ÙK›[šÜÈH
‹ŒWÌÌ
Bˆ›X\
[™^Ý\\ŽŽ“[šÈÂˆœ›ÛNˆØ\ÙK™[]Y\ÖÊ[™^	HWÌ
H
ˆ—KšYˆÎˆØ\ÙK™[]Y\ÖÊ[™^	HWÌ
H
ˆˆ
ÈWKšYˆÛÛ›™XÝ[Û—ÚYˆ›Ü›X]J”RT‹^Ú[™^ŒŸHŠKˆ]NˆYˆ
[™^ÈWÌ
H	HˆÂˆŒŒKLKLˆ‹š[Ê
BˆH[ÙHÂˆŒŒKLKLÈ‹š[Ê
BˆKˆ[™Ù\ÝÜÛÝ\˜ÙNˆÛÛYJYˆ
[™^ÈWÌ
H	HˆOHÂˆœÛÝ\˜ÙKXH‹š[Ê
BˆH[ÙHÂˆœÛÝ\˜ÙKXˆ‹š[Ê
BˆJKˆ‹›[š×Ý[\]K˜ÛÛ™J
BˆJBˆ˜ÛÛXÝ

NÂ‚ˆ]]]\Bˆ\Ž˜]]ÛX][Û—ØÛÛ^
Ø\ÙK‹Ý\ØÛÛ›™XÝ[ÛœË[Ý™\šY]Ë]š\X[^˜][Û‹˜Ø\ÙKšœÛÛˆŠNÂˆ\œYÙHHÝ\\ŽŽ•ÛÜšÜÜXÙTYÙNŽ‘]NÂˆ\™]WÛ[ÙHHÝ\\ŽŽ‘]S[ÙNŽ”™[][ÛœÚ\ÎÂˆ\›[š×ÝX›WÝšY]ÈHÝ\\ŽŽ“[šÕX›UšY]ÎŽÛÛ›™XÝ[ÛœÎÂˆ]ÛÛ^HYÝZNŽÛÛ^Ž™Y˜][

NÂˆ]]]œ˜[YHHYœ˜[YNŽ‘œ˜[YNŽ—Û™]×ÚÚ]\Ý

NÂˆ]Ý™\šY]×ÜÝ\YHÝŽ[YNŽ’[œÝ[Ž››ÝÊ
NÂˆ]Ý™\šY]ÈH™[™\—ÚXY\Ü×Ø\Ùœ˜[YJ	˜ÛÛ^	›]]\	›]]œ˜[YKŒ™XÎŽ›™]Ê
JNÂˆ]Ý™\šY]×Ùœ˜[YWÛœÈHÝ™\šY]×ÜÝ\Y™[\ÙY

K˜\×Û˜[›ÜÊ
NÂˆ\ÜÙ\Jˆš[™ÚXY\Ü×Ý^ÜÚ[
	›Ý™\šY]Ë”™\\š[™ÈÛÛ›™XÝ[ÛœÈÝ™\šY]ÈŠKš\×ÜÛÛYJ
Bˆš[™ÚXY\Ü×Ý^ÜÚ[
	›Ý™\šY]ËZ[[™ÈÛÛ›™XÝ[ÛœÈÝ™\šY]ÈŠKš\×ÜÛÛYJ
Bˆ
NÂˆ]š\œÝÜÛ˜\ÚÝÜ›ÙÜ™\ÜÈH\ˆ˜ÛÛ›™XÝ[Ûœ×ÝX›WÜÛ˜\ÚÝˆ˜\×Ü™YŠ
Bˆ™^XÝ
š[š]X[œ˜[YHÝ\È›Ý[™YÛ˜\ÚÝ™\\˜][ÛˆŠBˆ›™^Û[šÎÂˆ\ÜÙ\Jš\œÝÜÛ˜\ÚÝÜ›ÙÜ™\ÜÈˆ
NÂˆ\ÜÙ\Jš\œÝÜÛ˜\ÚÝÜ›ÙÜ™\ÜÈHÝ\\ŽŽÓÓ“‘PÕSÓ—ÕP“WÔÓTÒÕÐUÒ
NÂˆ]]]Ý™\šY]ÈHÝ™\šY]ÎÂˆ]]]Ý™\šY]×Ý[YHHŒÂˆ\™]WÜ]Y\žHH”RT‹LH‹š[Ê
NÂˆÝ™\šY]×Ý[YH
ÏHKŒÈŒŒÂˆ]Ùš[\™YÜ›ÙÜ™\Ü×Ùœ˜[YHBˆ™[™\—ÚXY\Ü×Ø\Ùœ˜[YJ	˜ÛÛ^	›]]\	›]]œ˜[YKÝ™\šY]×Ý[YK™XÎŽ›™]Ê
JNÂˆ]š[\™YÜÛ˜\ÚÝH\ˆ˜ÛÛ›™XÝ[Ûœ×ÝX›WÜÛ˜\ÚÝˆ˜\×Ü™YŠ
Bˆ™^XÝ
˜Ú[™ÙYÙX\˜Ú™\XÙ\ÈH\X[Û˜\ÚÝŠNÂˆ\ÜÙ\Ù\HJš[\™YÜÛ˜\ÚÝšÙ^K™]WÜ]Y\žK”RT‹LHŠNÂˆ\ÜÙ\Jš[\™YÜÛ˜\ÚÝ›™^Û[šÈHÝ\\ŽŽÓÓ“‘PÕSÓ—ÕP“WÔÓTÒÕÐUÒ
NÂˆ\™]WÜ]Y\žK˜ÛX\Š
NÂˆÝ™\šY]×Ý[YH
ÏHKŒÈŒŒÂˆ]Ü™\ÝÜ™YÜ›ÙÜ™\Ü×Ùœ˜[YHBˆ™[™\—ÚXY\Ü×Ø\Ùœ˜[YJ	˜ÛÛ^	›]]\	›]]œ˜[YKÝ™\šY]×Ý[YK™XÎŽ›™]Ê
JNÂˆ\ÜÙ\Jˆ\˜ÛÛ›™XÝ[Ûœ×ÝX›WÜÛ˜\ÚÝˆ˜\×Ü™YŠ
Bˆ™^XÝ
œ™\ÝÜ™YÙX\˜Ú™\XÙ\ÈHš[\™Y\X[Û˜\ÚÝŠBˆšÙ^Bˆ™]WÜ]Y\žBˆš\×Ù[\J
Bˆ
NÂ‚ˆ]ÛÜšÙ\—ÜÝ\ÙXY[™HHÝŽ[YNŽ’[œÝ[Ž››ÝÊ
H
ÈÝŽ[YNŽ‘\˜][ÛŽŽ™œ›ÛWÜÙXÜÊŒ
NÂˆÚ[H\˜ÛÛ›™XÝ[Ûœ×ÝX›WÝÛÜšÙ\‹š\×Û›Û™J
HÂˆ\ÜÙ\JˆÝŽ[YNŽ’[œÝ[Ž››ÝÊ
HÛÜšÙ\—ÜÝ\ÙXY[™KˆŒ[HÛ˜\ÚÝ™XXÚ\ÈHÝ™\šY]ÈÛÜšÙ\ˆÚ][ˆŒÙXÛÛ™È‚ˆ
NÂˆÝŽ™XYŽœÛY\
ÝŽ[YNŽ‘\˜][ÛŽŽ™œ›ÛWÛZ[\ÊŠJNÂˆÝ™\šY]×Ý[YH
ÏHKŒÈŒŒÂˆ]ÝÛÜšÙ\—ÜÝ\Ùœ˜[YHH™[™\—ÚXY\Ü×Ø\Ùœ˜[YJˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆÝ™\šY]×Ý[YKˆ™XÎŽ›™]Ê
Kˆ
NÂˆBˆ]ØœÛÛ]WÝÛÜšÙ\—ØØ[˜Ù[H\ˆ˜ÛÛ›™XÝ[Ûœ×ÝX›WÝÛÜšÙ\‚ˆ˜\×Ü™YŠ
Bˆ™^XÝ
›Ý™\šY]ÈÛÜšÙ\ˆÝ\ÈY\ˆ˜]ÚYÛ˜\ÚÝŠBˆ˜Ø[˜Ù[ˆ˜ÛÛ™J
NÂˆ\™]WÜ]Y\žHH”RT‹LH‹š[Ê
NÂˆÝ™\šY]×Ý[YH
ÏHKŒÈŒŒÂˆ]Ùš[\™YÝÛÜšÙ\—Ùœ˜[YHBˆ™[™\—ÚXY\Ü×Ø\Ùœ˜[YJ	˜ÛÛ^	›]]\	›]]œ˜[YKÝ™\šY]×Ý[YK™XÎŽ›™]Ê
JNÂˆ\ÜÙ\JØœÛÛ]WÝÛÜšÙ\—ØØ[˜Ù[›ØY
ÝŽœÞ[˜ÎŽ˜]ÛZXÎŽ“Ü™\š[™ÎŽXÜ]Z\™JJNÂˆ\ÜÙ\Ù\HJˆ\˜ÛÛ›™XÝ[Ûœ×ÝX›WØØXÚBˆ˜\×Ü™YŠ
Bˆ™^XÝ
›™]ÈÙX\˜ÚÚÝÜÈÝ\œ™[ØY[™ÈÝ]HŠBˆšÙ^Bˆ™]WÜ]Y\žKˆ”RT‹LH‚ˆ
NÂˆ\ÜÙ\Jˆ\˜ÛÛ›™XÝ[Ûœ×ÝX›WØØXÚBˆ˜\×Ü™YŠ
Bˆš\×ÜÛÛYWØ[™
ØXÚ_ØXÚK™Ü›Ý\Ëš\×Û›Û™J
JBˆ
NÂˆ\™]WÜ]Y\žK˜ÛX\Š
NÂˆÝ™\šY]×Ý[YH
ÏHKŒÈŒŒÂˆ]Ü™\ÝÜ™YÙ[Ü›ÙÜ™\Ü×Ùœ˜[YHBˆ™[™\—ÚXY\Ü×Ø\Ùœ˜[YJ	˜ÛÛ^	›]]\	›]]œ˜[YKÝ™\šY]×Ý[YK™XÎŽ›™]Ê
JNÂˆ\ÜÙ\Jˆ\˜ÛÛ›™XÝ[Ûœ×ÝX›WÜÛ˜\ÚÝˆ˜\×Ü™YŠ
Bˆ™^XÝ
œ™\ÝÜ™YÙX\˜ÚÝ\ÈHœ™\Ú[XØ\ÙHÛ˜\ÚÝŠBˆšÙ^Bˆ™]WÜ]Y\žBˆš\×Ù[\J
Bˆ
NÂˆ]]]™XYWÙœ˜[YWÛœÈHÂˆ]™XYWÙXY[™HHÝŽ[YNŽ’[œÝ[Ž››ÝÊ
H
ÈÝŽ[YNŽ‘\˜][ÛŽŽ™œ›ÛWÜÙXÜÊŒ
NÂˆÚ[HX\ˆ˜ÛÛ›™XÝ[Ûœ×ÝX›WØØXÚBˆ˜\×Ü™YŠ
Bˆš\×ÜÛÛYWØ[™
ØXÚ_ØXÚK™Ü›Ý\Ëš\×ÜÛÛYJ
JBˆÂˆ\ÜÙ\JˆÝŽ[YNŽ’[œÝ[Ž››ÝÊ
H™XYWÙXY[™KˆŒ[HÝ™\šY]ÈÛÜšÙ\ˆÛÛ\]\ÈÚ][ˆŒÙXÛÛ™È‚ˆ
NÂˆÝŽ™XYŽœÛY\
ÝŽ[YNŽ‘\˜][ÛŽŽ™œ›ÛWÛZ[\ÊŠJNÂˆÝ™\šY]×Ý[YH
ÏHKŒÈŒŒÂˆ]œ˜[YWÜÝ\YHÝŽ[YNŽ’[œÝ[Ž››ÝÊ
NÂˆÝ™\šY]ÈH™[™\—ÚXY\Ü×Ø\Ùœ˜[YJˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆÝ™\šY]×Ý[YKˆ™XÎŽ›™]Ê
Kˆ
NÂˆ™XYWÙœ˜[YWÛœÈHœ˜[YWÜÝ\Y™[\ÙY

K˜\×Û˜[›ÜÊ
NÂˆBˆ]Ý™\šY]×Ý^HÛÛXÝÚXY\Ü×Ý^Ê	›Ý™\šY]ÊNÂˆ\ÜÙ\JˆÝ™\šY]×Ý^ˆš]\Š
Bˆ˜[žJ^^˜ÛÛZ[œÊŒL[šÈ™XÛÜ™ÈŠJBˆ
NÂˆ\ÜÙ\JˆÝ™\šY]×Ý^ˆš]\Š
Bˆ˜[žJ^^˜ÛÛZ[œÊL[]K\Z\ˆÛÛ›™XÝ[ÛœÈŠJBˆ
NÂˆ]š\ÚX›WÜZ\œÈHÝ™\šY]×Ý^ˆš]\Š
Bˆ™š[\Š^^œÝ\×ÝÚ]
•šY]ÈŒ™XÛÜ™ÈŠJBˆ˜ÛÝ[

NÂˆ\ÜÙ\Jˆš\ÚX›WÜZ\œÈˆ	‰ˆš\ÚX›WÜZ\œÈLˆ›Û›HšY]ÜÜÛÛ›™XÝ[ÛˆZ\œÈÚÝ[™HZ[ÈÛÝÝš\ÚX›WÜZ\œßH‚ˆ
NÂˆ]ØXÚYÜ›ÝÜÈH\ˆ˜ÛÛ›™XÝ[Ûœ×ÝX›WØØXÚBˆ˜\×Ü™YŠ
Bˆ™^XÝ
›Ý™\šY]È™\\™Y]ÈØXÚHŠBˆš[™XÙ\Âˆ˜ÛÛ™J
NÂˆ]]]ØXÚYÙœ˜[YWÜØ[\\ÈH™XÎŽ›™]Ê
NÂˆ›ÜˆØ[\H[ˆ‹HÂˆ]Ý\YHÝŽ[YNŽ’[œÝ[Ž››ÝÊ
NÂˆ]œ˜[YWÜÚ\\ÈH™[™\—ÚXY\Ü×Ø\Ùœ˜[YJˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆÝ™\šY]×Ý[YH
È
Ø[\H
ÈJH\ÈÈŒŒˆ™XÎŽ›™]Ê
Kˆ
NÂˆØXÚYÙœ˜[YWÜØ[\\Ëœ\Ú
Ý\Y™[\ÙY

K˜\×Û˜[›ÜÊ
JNÂˆ\ÜÙ\Jš[™ÚXY\Ü×Ý^ÜÚ[
	™œ˜[YWÜÚ\\Ë•šY]ÈŒ™XÛÜ™ÈŠKš\×ÜÛÛYJ
JNÂˆBˆØXÚYÙœ˜[YWÜØ[\\ËœÛÜÝ[œÝX›J
NÂˆ]ØXÚYÛYYX[—ÛœÈHØXÚYÙœ˜[YWÜØ[\\ÖØØXÚYÙœ˜[YWÜØ[\\Ë›[Š
HÈ—NÂˆ\ÜÙ\JÝŽœÞ[˜ÎŽ\˜ÎŽœ—Ù\Jˆ	˜ØXÚYÜ›ÝÜËˆ	˜\˜ÛÛ›™XÝ[Ûœ×ÝX›WØØXÚBˆ˜\×Ü™YŠ
Bˆ™^XÝ
˜ØXÚH\È™]Z[™Y™]ÙY[ˆ™\Z[œ˜[Y\ÈŠBˆš[™XÙ\Âˆ
JNÂˆ\š[ˆJˆ™[œÙHÛÛ›™XÝ[ÛœÈÝYÙYØY[™Îˆš\œÝœ˜[YHÛÝ™\šY]×Ùœ˜[YWÛœßHœËš\œÝ™XYHœ˜[YHÜ™XYWÙœ˜[YWÛœßHœËHØ\›HØXÚYYYX[ˆØØXÚYÛYYX[—ÛœßHœÈ›ÜˆLÈ[]Y\Ë[H™XÛÜ™ËZÈZ\œËÝš\ÚX›WÜZ\œßHš\ÚX›HZ\ˆXÝ[ÛœÈ‚ˆ
NÂˆYˆXÙ™ÈJXY×Ø\ÜÙ\[ÛœÊHÂˆ]œ˜[YWØYÙ]ÛœÈHM—ÍÌÌÂˆ\ÜÙ\JˆÝ™\šY]×Ùœ˜[YWÛœÈœ˜[YWØYÙ]ÛœËˆœ™[X\ÙHÛÛ›™XÝ[ÛœÈ›ÙÜ™\ÜÈœ˜[YH^ÙYYYM‹È\ÎˆÛÝ™\šY]×Ùœ˜[YWÛœßHœÈ‚ˆ
NÂˆ\ÜÙ\Jˆ™XYWÙœ˜[YWÛœÈœ˜[YWØYÙ]ÛœËˆœ™[X\ÙHÛÛ›™XÝ[ÛœÈ™XYHœ˜[YH^ÙYYYM‹È\ÎˆÜ™XYWÙœ˜[YWÛœßHœÈ‚ˆ
NÂˆ\ÜÙ\JˆØXÚYÛYYX[—ÛœÈœ˜[YWØYÙ]ÛœËˆœ™[X\ÙHÛÛ›™XÝ[ÛœÈØXÚY™\Z[^ÙYYYM‹È\ÎˆØØXÚYÛYYX[—ÛœßHœÈ‚ˆ
NÂˆB‚ˆ\™]WÜ]Y\žHH”RT‹LH‹š[Ê
NÂˆ]]]š[\—Ý[YHHÝ™\šY]×Ý[YH
ÈKŒÂˆ]]]š[\™YBˆ™[™\—ÚXY\Ü×Ø\Ùœ˜[YJ	˜ÛÛ^	›]]\	›]]œ˜[YKš[\—Ý[YK™XÎŽ›™]Ê
JNÂˆ]š[\—ÙXY[™HHÝŽ[YNŽ’[œÝ[Ž››ÝÊ
H
ÈÝŽ[YNŽ‘\˜][ÛŽŽ™œ›ÛWÜÙXÜÊŒ
NÂˆÚ[HX\ˆ˜ÛÛ›™XÝ[Ûœ×ÝX›WØØXÚBˆ˜\×Ü™YŠ
Bˆš\×ÜÛÛYWØ[™
ØXÚ_ØXÚK™Ü›Ý\Ëš\×ÜÛÛYJ
JBˆÂˆ\ÜÙ\JˆÝŽ[YNŽ’[œÝ[Ž››ÝÊ
Hš[\—ÙXY[™Kˆ™š[\™YÝ™\šY]ÈÛÜšÙ\ˆÛÛ\]\ÈÚ][ˆŒÙXÛÛ™È‚ˆ
NÂˆÝŽ™XYŽœÛY\
ÝŽ[YNŽ‘\˜][ÛŽŽ™œ›ÛWÛZ[\ÊŠJNÂˆš[\—Ý[YH
ÏHKŒÈŒŒÂˆš[\™YBˆ™[™\—ÚXY\Ü×Ø\Ùœ˜[YJ	˜ÛÛ^	›]]\	›]]œ˜[YKš[\—Ý[YK™XÎŽ›™]Ê
JNÂˆBˆ\ÜÙ\JˆÛÛXÝÚXY\Ü×Ý^Ê	™š[\™Y
Bˆš]\Š
Bˆ˜[žJ^^˜ÛÛZ[œÊŒH[šÈ™XÛÜ™ÈŠJBˆ
NÂˆ]š[\™YÜ›ÝÜÈH\ˆ˜ÛÛ›™XÝ[Ûœ×ÝX›WØØXÚBˆ˜\×Ü™YŠ
Bˆ™^XÝ
œÙX\˜Ú]Y\žHZ[ÈH™]ÈØXÚH[žHŠBˆš[™XÙ\Âˆ˜ÛÛ™J
NÂˆ\ÜÙ\Ù\HJš[\™YÜ›ÝÜË›[Š
KJNÂˆ\ÜÙ\J\ÝŽœÞ[˜ÎŽ\˜ÎŽœ—Ù\J	˜ØXÚYÜ›ÝÜË	™š[\™YÜ›ÝÜÊJNÂ‚ˆ\™]WÜ]Y\žK˜ÛX\Š
NÂˆ]]]™\ÝÜ™WÝ[YHHš[\—Ý[YH
ÈKŒÂˆ]]]™\ÝÜ™YBˆ™[™\—ÚXY\Ü×Ø\Ùœ˜[YJ	˜ÛÛ^	›]]\	›]]œ˜[YK™\ÝÜ™WÝ[YK™XÎŽ›™]Ê
JNÂˆ]™\ÝÜ™WÙXY[™HHÝŽ[YNŽ’[œÝ[Ž››ÝÊ
H
ÈÝŽ[YNŽ‘\˜][ÛŽŽ™œ›ÛWÜÙXÜÊŒ
NÂˆÚ[HX\ˆ˜ÛÛ›™XÝ[Ûœ×ÝX›WØØXÚBˆ˜\×Ü™YŠ
Bˆš\×ÜÛÛYWØ[™
ØXÚ_ØXÚK™Ü›Ý\Ëš\×ÜÛÛYJ
JBˆÂˆ\ÜÙ\JˆÝŽ[YNŽ’[œÝ[Ž››ÝÊ
H™\ÝÜ™WÙXY[™Kˆœ™\ÝÜ™YÝ™\šY]ÈÛÜšÙ\ˆÛÛ\]\ÈÚ][ˆŒÙXÛÛ™È‚ˆ
NÂˆÝŽ™XYŽœÛY\
ÝŽ[YNŽ‘\˜][ÛŽŽ™œ›ÛWÛZ[\ÊŠJNÂˆ™\ÝÜ™WÝ[YH
ÏHKŒÈŒŒÂˆ™\ÝÜ™YBˆ™[™\—ÚXY\Ü×Ø\Ùœ˜[YJ	˜ÛÛ^	›]]\	›]]œ˜[YK™\ÝÜ™WÝ[YK™XÎŽ›™]Ê
JNÂˆBˆ\ÜÙ\JˆÛÛXÝÚXY\Ü×Ý^Ê	œ™\ÝÜ™Y
Bˆš]\Š
Bˆ˜[žJ^^˜ÛÛZ[œÊŒL[šÈ™XÛÜ™ÈŠJBˆ
NÂˆ\ÜÙ\Ù\HJˆ\˜ÛÛ›™XÝ[Ûœ×ÝX›WØØXÚBˆ˜\×Ü™YŠ
Bˆ™^XÝ
˜ÛX\™Y]Y\žH™XZ[È[[™^ŠBˆš[™XÙ\Âˆ›[Š
KˆWÌÌˆ
NÂˆ\š[˜[Y]WÛ™]ÛÜš×ÙÜ›Ý\Ê
NÂˆ\ÜÙ\J\˜ÛÛ›™XÝ[Ûœ×ÝX›WØØXÚKš\×Û›Û™J
JNÂ‚ˆ\›[š×ÝX›WÝšY]ÈHÝ\\ŽŽ“[šÕX›UšY]ÎŽ“[šÔ™XÛÜ™ÎÂˆ\›[š×ÜÛÜHÝ\\ŽŽ“[šÔÛÜŽ‘]NÂˆ]
ÛÜYÜ›ÝÜËÊHH\œ™\\™WØÛÛ›™XÝ[Û—ÝX›WÜ›ÝÜÊ›Û™JNÂˆ\ÜÙ\Ù\HJ\˜Ø\ÙK›[šÜÖÜÛÜYÜ›ÝÜÖÌWK˜ÛÛ›™XÝ[Û—ÚY”RT‹LŠNÂˆ\ÜÙ\J\ÝŽœÞ[˜ÎŽ\˜ÎŽœ—Ù\J	˜ØXÚYÜ›ÝÜË	œÛÜYÜ›ÝÜÊJNÂˆ\›[š×ÝX›WÝšY]ÈHÝ\\ŽŽ“[šÕX›UšY]ÎŽ“[šÔ™XÛÜ™ÎÂˆ]
™XÛÜ™Ü›ÝÜË™XÛÜ™ÙÜ›Ý\ÊHH\œ™\\™WØÛÛ›™XÝ[Û—ÝX›WÜ›ÝÜÊ›Û™JNÂˆ\ÜÙ\J™XÛÜ™ÙÜ›Ý\Ëš\×Û›Û™J
JNÂˆ\ÜÙ\Ù\HJ\˜Ø\ÙK›[šÜÖÜ™XÛÜ™Ü›ÝÜÖÌWWK˜ÛÛ›™XÝ[Û—ÚY”RT‹LHŠNÂˆ\ÜÙ\JÝŽœÞ[˜ÎŽ\˜ÎŽœ—Ù\J	œÛÜYÜ›ÝÜË	œ™XÛÜ™Ü›ÝÜÊJNÂˆ\›[š×ÝX›WÝšY]ÈHÝ\\ŽŽ“[šÕX›UšY]ÎŽÛÛ›™XÝ[ÛœÎÂˆ]]][\˜XÝ[Û—Ý[YHH™\ÝÜ™WÝ[YH
ÈKŒÂˆ]ÈBˆ™[™\—Ý[[ØÛÛ›™XÝ[Ûœ×Ü™XYJ	˜ÛÛ^	›]]\	›]]œ˜[YK	›]][\˜XÝ[Û—Ý[YJNÂ‚ˆ]ØÛÜYÙ[]HH\˜Ø\ÙK™[]Y\ÖÌ—KšYÂˆ\›[š×ÝX›WÝšY]ÈHÝ\\ŽŽ“[šÕX›UšY]ÎŽ“[šÔ™XÛÜ™ÎÂˆ\˜ÛÛ›™XÝ[Ûœ×Ù›Ü—ÜÙ[XÝYHYNÂˆ\œÙ[XÝYHÛÛYJØÛÜYÙ[]JNÂˆ]
ØÛÜYÜ›ÝÜËÊHH\œ™\\™WØÛÛ›™XÝ[Û—ÝX›WÜ›ÝÜÊÛÛYJØÛÜYÙ[]JJNÂˆ\ÜÙ\Ù\HJØÛÜYÜ›ÝÜË›[Š
KŒ
NÂˆ\™]WÜÛÝ\˜ÙWÙš[\ˆHÛÛYJœÛÝ\˜ÙKXˆ‹š[Ê
JNÂˆ]
ÛÝ\˜ÙWÜ›ÝÜËÊHH\œ™\\™WØÛÛ›™XÝ[Û—ÝX›WÜ›ÝÜÊÛÛYJØÛÜYÙ[]JJNÂˆ\ÜÙ\Ù\HJÛÝ\˜ÙWÜ›ÝÜË›[Š
KL
NÂˆ\˜ÛÛ›™XÝ[Ûœ×ÜZ\—Ùš[\ˆHÛÛYJ
\˜Ø\ÙK™[]Y\ÖÌ—KšY\˜Ø\ÙK™[]Y\ÖÌ×KšY
JNÂˆ\˜ÛÛ›™XÝ[Ûœ×ÝÚ][—Ý[Y[[™WÜ˜[™ÙHHYNÂˆ]˜[X\žWÝ\™BˆÝ\\ŽŽœ\œÙWÚ\Û×Ù]WÛÜ™[˜[
ŒŒKLKLÈŠK™^XÝ
œÞ[]XÈ]H\œÙ\ÈŠNÂˆ\[Y[[™WÜ˜[™ÙHHÛÛYJ
˜[X\žWÝ\™˜[X\žWÝ\™
JNÂˆ]
š[\™YÜ›ÝÜËÊHH\œ™\\™WØÛÛ›™XÝ[Û—ÝX›WÜ›ÝÜÊÛÛYJØÛÜYÙ[]JJNÂˆ\ÜÙ\Ù\HJš[\™YÜ›ÝÜË›[Š
KL
NÂ‚ˆ\›[š×ÝX›WÝšY]ÈHÝ\\ŽŽ“[šÕX›UšY]ÎŽÛÛ›™XÝ[ÛœÎÂˆ[\˜XÝ[Û—Ý[YH
ÏHKŒÂˆ]ÈBˆ™[™\—Ý[[ØÛÛ›™XÝ[Ûœ×Ü™XYJ	˜ÛÛ^	›]]\	›]]œ˜[YK	›]][\˜XÝ[Û—Ý[YJNÂˆ]š[\™YÛÝ™\šY]ÈH\ˆ˜ÛÛ›™XÝ[Ûœ×ÝX›WØØXÚBˆ˜\×Ü™YŠ
Bˆ™^XÝ
™š[\™YÛÛ›™XÝ[ÛœÈÛÜšÙ\ˆX›\Ú\È]È™\Ý[ŠNÂˆ\ÜÙ\Jš[\™YÛÝ™\šY]ËšÙ^K[Y[[™WÙš[\ŠNÂˆ\ÜÙ\Ù\HJˆš[\™YÛÝ™\šY]ËšÙ^K[Y[[™WÜ˜[™ÙKˆÛÛYJ
˜[X\žWÝ\™˜[X\žWÝ\™
JBˆ
NÂˆ\ÜÙ\Ù\HJš[\™YÛÝ™\šY]Ëš[™XÙ\Ë›[Š
KL
NÂˆ\ÜÙ\Ù\HJˆš[\™YÛÝ™\šY]Âˆ™Ü›Ý\Âˆ˜\×Ü™YŠ
Bˆ™^XÝ
™š[\™YÜ›Ý\ÈX›\ÚÙÙ]\ˆŠBˆ›[Š
KˆBˆ
NÂ‚ˆ\˜ÛÛ›™XÝ[Ûœ×ÜZ\—Ùš[\ˆH›Û™NÂˆ\˜ÛÛ›™XÝ[Ûœ×Ù›Ü—ÜÙ[XÝYH˜[ÙNÂˆ\œÙ[XÝYH›Û™NÂˆ\™]WÜÛÝ\˜ÙWÙš[\ˆH›Û™NÂˆ\˜ÛÛ›™XÝ[Ûœ×ÝÚ][—Ý[Y[[™WÜ˜[™ÙHH˜[ÙNÂˆ\[Y[[™WÜ˜[™ÙHH›Û™NÂˆ\›[š×ÜÛÜHÝ\\ŽŽ“[šÔÛÜŽ‘]NÂˆ\š[˜[Y]WÛ™]ÛÜš×ÙÜ›Ý\Ê
NÂ‚ˆ\›[š×ÝX›WÝšY]ÈHÝ\\ŽŽ“[šÕX›UšY]ÎŽÛÛ›™XÝ[ÛœÎÂˆ[\˜XÝ[Û—Ý[YH
ÏHKŒÂˆ]ÈBˆ™[™\—Ý[[ØÛÛ›™XÝ[Ûœ×Ü™XYJ	˜ÛÛ^	›]]\	›]]œ˜[YK	›]][\˜XÝ[Û—Ý[YJNÂˆ]]]ÛXÚ×Ý[YHH[\˜XÝ[Û—Ý[YH
ÈKŒÈŒŒÂˆ]ÈHÛXÚ×ÚXY\Ü×Ý^
ˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆ	›]]ÛXÚ×Ý[YKˆ•šY]ÈŒ™XÛÜ™È‹ˆ
NÂˆ\ÜÙ\JX]Ú\ÈJˆ\›[š×ÝX›WÝšY]ËˆÝ\\ŽŽ“[šÕX›UšY]ÎŽ“[šÔ™XÛÜ™Âˆ
JNÂˆ\ÜÙ\J\˜ÛÛ›™XÝ[Ûœ×ÜZ\—Ùš[\‹š\×ÜÛÛYJ
JNÂˆ]Z\—Ü™XÛÜ™ÈH™[™\—ÚXY\Ü×Ø\Ùœ˜[YJˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆÛXÚ×Ý[YH
ÈKŒÈŒŒˆ™XÎŽ›™]Ê
Kˆ
NÂˆ\ÜÙ\JˆÛÛXÝÚXY\Ü×Ý^Ê	œZ\—Ü™XÛÜ™ÊBˆš]\Š
Bˆ˜[žJ^^˜ÛÛZ[œÊŒŒ[šÈ™XÛÜ™ÈŠJBˆ
NÂˆ\ÜÙ\Jš[™ÚXY\Ü×Ý^ÜÚ[
	œZ\—Ü™XÛÜ™ËÛX\ˆZ\ˆš[\ˆŠKš\×ÜÛÛYJ
JNÂ‚ˆ\™]WÛ[ÙHHÝ\\ŽŽ‘]S[ÙNŽ‘[]Y\ÎÂˆ\˜ÛÛ›™XÝ[Ûœ×ÜZ\—Ùš[\ˆH›Û™NÂˆ][]Y\×ÝšY]×Ý[YHHÛXÚ×Ý[YH
È‹ŒÈŒŒÂˆ][]Y\×ÝšY]ÈH™[™\—ÚXY\Ü×Ø\Ùœ˜[YJˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆ[]Y\×ÝšY]×Ý[YKˆ™XÎŽ›™]Ê
Kˆ
NÂˆ][]WÝ^HÛÛXÝÚXY\Ü×Ý^Ê	™[]Y\×ÝšY]ÊNÂˆ\ÜÙ\Jˆ[]WÝ^ˆš]\Š
Bˆ˜[žJ^^˜ÛÛZ[œÊŒL[]H™XÛÜ™ÈŠJBˆ
NÂˆ]š\ÚX›WÙ[]Y\ÈH[]WÝ^ˆš]\Š
Bˆ™š[\Š^^œÝ\×ÝÚ]
”Ý™\ÜÈ[]HŠJBˆ˜ÛÝ[

NÂˆ\ÜÙ\Jˆš\ÚX›WÙ[]Y\Èˆ	‰ˆš\ÚX›WÙ[]Y\ÈLˆ›Û›HšY]ÜÜ[]H›ÝÜÈÚÝ[Z[ÈÛÝÝš\ÚX›WÙ[]Y\ßH‚ˆ
NÂˆ]ØXÚYÙYÜ™Y\ÈH\ˆ˜ÛÛ›™XÝYÙ[]WØÛÝ[×ØØXÚBˆ˜\×Ü™YŠ
Bˆ™^XÝ
™[]HX›H™\\™\ÈYÜ™YHÛÝ[ÈŠBˆ˜ÛÝ[Âˆ˜ÛÛ™J
NÂˆ]]][]WÝZ[H™XÎŽ›™]Ê
NÂˆ›ÜˆÝ\[ˆ‹ŒÌˆÂˆ[]WÝZ[H™[™\—ÚXY\Ü×Ø\Ùœ˜[YWØ]
ˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆ[]Y\×ÝšY]×Ý[YH
È
Ý\
ÈJH\ÈÈŒŒˆ™XÈVÂˆYÝZNŽ‘]™[Ž”Ú[\“[Ý™Y
YÝZNŽœÜÌŠLŒÌŒ
JKˆYÝZNŽ‘]™[Ž“[Ý\ÙUÚY[Âˆ[š]ˆYÝZNŽ“[Ý\ÙUÚY[[š]Ž”Ú[ˆ[NˆYÝZNŽ™XÌŠŒLŒÌŒ
Kˆ[ÙYšY\œÎˆYÝZNŽ“[ÙYšY\œÎŽ™Y˜][

KˆKˆKˆYÝZNŽ™XÌŠMŒLŒ
Kˆ
NÂˆYˆš[™ÚXY\Ü×Ý^ÜÚ[
	™[]WÝZ[”Ý™\ÜÈ[]HNNNHŠKš\×ÜÛÛYJ
HÂˆœ™XZÎÂˆBˆBˆ\ÜÙ\Jˆš[™ÚXY\Ü×Ý^ÜÚ[
	™[]WÝZ[”Ý™\ÜÈ[]HNNNHŠKš\×ÜÛÛYJ
Kˆš\X[^™Y[]HX›H]\ÝØÜ›ÛÈH\ÝÙˆL[]Y\È‚ˆ
NÂˆ\ÜÙ\JÝŽœÞ[˜ÎŽ\˜ÎŽœ—Ù\Jˆ	˜ØXÚYÙYÜ™Y\Ëˆ	˜\˜ÛÛ›™XÝYÙ[]WØÛÝ[×ØØXÚBˆ˜\×Ü™YŠ
Bˆ™^XÝ
™YÜ™YHØXÚH\È™]\ÙY\š[™ÈØÜ›Û[™ÈŠBˆ˜ÛÝ[Âˆ
JNÂˆ\š[˜[Y]WÛ™]ÛÜš×ÙÜ›Ý\Ê
NÂˆ\ÜÙ\J\˜ÛÛ›™XÝYÙ[]WØÛÝ[×ØØXÚKš\×Û›Û™J
JNÂˆB‚ˆÖÝ\ÝBˆ›ˆÙ[Ù\ÚX×Û^Y\—Ü›ÝÜ×Ýš\X[^™WÙY\Ý[—ÝÝ\Ø[™Ù[]WØÚZ[Š
HÂˆ]]]Ø\ÙNˆØ\ÙQš[HBˆÙ\™WÚœÛÛŽŽ™œ›ÛWÜÝŠ[˜ÛYWÜÝˆJ‹‹‹Ùš^\™\ËØÚ\ØÛÜœ™XÝ™\ÜË˜Ø\ÙKšœÛÛˆŠJBˆ™^XÝ
˜ÛÜœ™XÝ™\ÜÈš^\™H\œÙ\ÈŠNÂˆØ\ÙK™[]Y\ÈH
‹ŒLÌ
Bˆ›X\
[™^Âˆ]]][]HH^[Ý]Ù[]J	™›Ü›X]J‘Y\[]HÚ[™^Œ_HŠK”T”ÓÓˆ‹˜[ÙJNÂˆ[]KšYH]ZYŽ™œ›ÛWÝLLŽ
MÌ
È[™^\ÈLLŽ
NÂˆ[]BˆJBˆ˜ÛÛXÝ

NÂˆØ\ÙK›[šÜË˜ÛX\Š
NÂˆ]ÜšYÚ[ˆHØ\ÙK™[]Y\ÖÌKšYÂˆ]^Y\œÈHØ\ÙK™[]Y\ÖÌK‹—Bˆš]\Š
Bˆ›X\
[]_™XÈVÙ[]KšYJBˆ˜ÛÛXÝ

NÂˆ]]]\H\Ž˜]]ÛX][Û—ØÛÛ^
Ø\ÙK‹Ý\ÙÙ[Ù\ÚXËYY\XÚZ[‹˜Ø\ÙKšœÛÛˆŠNÂˆ\œYÙHHÝ\\ŽŽ•ÛÜšÜÜXÙTYÙNŽÚ\Âˆ\œÙ[XÝYHÛÛYJÜšYÚ[ŠNÂˆ\›™]ÛÜš×Ü›Þ[Z]WØ[˜[\Ú\ÈHÛÛYJ
ˆÜšYÚ[‹ˆÝŽœÞ[˜ÎŽ\˜ÎŽ›™]ÊÝ\\ŽŽœ›Þ[Z]NŽ[˜[\Ú\ÈÂˆ™XXÚX›WÙ[]WØÛÝ[ˆWÎNNKˆ^Y\œËˆ‹œÝ\\ŽŽœ›Þ[Z]NŽ[˜[\Ú\ÎŽ™Y˜][

BˆJKˆ
JNÂ‚ˆ]ÛÛ^HYÝZNŽÛÛ^Ž™Y˜][

NÂˆ]]]œ˜[YHHYœ˜[YNŽ‘œ˜[YNŽ—Û™]×ÚÚ]\Ý

NÂˆ]šY]ÜÜHYÝZNŽ™XÌŠWÍŒWÍŒŒ
NÂˆ]]][YHHŒÂˆ][š]X[H™[™\—ÚXY\Ü×Ø\Ùœ˜[YWØ]
ˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆ[YKˆ™XÎŽ›™]Ê
KˆšY]ÜÜˆ
NÂˆ\ÜÙ\JˆÛÛXÝÚXY\Ü×Ý^Ê	š[š]X[
Bˆš]\Š
Bˆ˜[žJ^^˜ÛÛZ[œÊŽNNNH™XXÚX›H[]Y\ÈXÜ›ÜÜÈNNNHÜ^Y\œÈŠJBˆ
NÂˆ]š\ÚX›WØXÝ[ÛœÈHÛÛXÝÚXY\Ü×Ý^Ê	š[š]X[
Bˆš]\Š
Bˆ™š[\Š^^˜\×ÜÝŠ
HOH”ÚÝÈ^Y\ˆŠBˆ˜ÛÝ[

NÂˆ\ÜÙ\Jˆš\ÚX›WØXÝ[ÛœÈˆ	‰ˆš\ÚX›WØXÝ[ÛœÈLˆ›Û›Hš\ÚX›HÜ›ÝÜÈÚÝ[™HZ[ÈÛÝÝš\ÚX›WØXÝ[ÛœßH‚ˆ
NÂ‚ˆ]XY[™HHÝŽ[YNŽ’[œÝ[Ž››ÝÊ
H
ÈÝŽ[YNŽ‘\˜][ÛŽŽ™œ›ÛWÜÙXÜÊJNÂˆÚ[HX\ˆ˜Ú\Ù[]WÜÜÚ][Û—ØØXÚBˆ˜\×Ü™YŠ
Bˆš\×ÜÛÛYWØ[™
ØXÚ_ÂˆØXÚK˜Ú\ÚYOH\˜Ø\ÙK˜XÝ]™WØÚ\ÚYˆ	‰ˆØXÚK™Ü˜\Ü™]š\Ú[ÛˆOH\›[ÜÝØÛÛ›™XÝYÙÜ˜\Ü™]š\Ú[Û‚ˆ	‰ˆØXÚKž›ÛÛHOH\˜Ú\Þ›ÛÛBˆ	‰ˆØXÚKœ[ˆOH\˜Ú\Ü[‚ˆJBˆ\˜Ú\Ù[]WÜÜÚ][Û—ÝÛÜšÙ\‹š\×ÜÛÛYJ
BˆÂˆ\ÜÙ\JˆÝŽ[YNŽ’[œÝ[Ž››ÝÊ
HXY[™Kˆ˜Ú\Ù[ÛY]žH™XÛÛY\È™XYH™Y›Ü™HH]\›Z[š\ÝXÈ[™[™ËZ[™^›Ø™H‚ˆ
NÂˆÝŽ™XYŽœÛY\
ÝŽ[YNŽ‘\˜][ÛŽŽ™œ›ÛWÛZ[\ÊJJNÂˆ[YH
ÏHKŒÈŒŒÂˆ™[™\—ÚXY\Ü×Ø\Ùœ˜[YWØ]
ˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆ[YKˆ™XÎŽ›™]Ê
KˆšY]ÜÜˆ
NÂˆB‚ˆ][™[™×ÚÙ^HHÂˆ]ØXÚHH\ˆ˜Ú\Ù[]WÜÜÚ][Û—ØØXÚBˆ˜\×Ü™YŠ
Bˆ™^XÝ
˜Ý\œ™[Ú\Ù[ÛY]žH\ÈØXÚYŠNÂˆÝ\\ŽŽÚ\[]TÜÚ][Û•ÛÜšÙ\’Ù^HÂˆÚ\ÚYˆØXÚK˜Ú\ÚYˆÜ˜\Ü™]š\Ú[ÛŽˆØXÚK™Ü˜\Ü™]š\Ú[Û‹ˆšY]ÜÜˆØXÚKšY]ÜÜˆ›ÛÛNˆØXÚKž›ÛÛKˆ[ŽˆØXÚKœ[‹ˆÛÛÜ™[˜]\ÎˆØXÚK˜ÛÛÜ™[˜]\Ëˆ[˜ÛYYÛ[š×Ú[™XÙ\ÎˆØXÚKš[˜ÛYYÛ[š×Ú[™XÙ\Ë˜ÛÛ™J
KˆBˆNÂˆ]
ÝÛÜšÙ\—ÜÙ[™\‹ÛÜšÙ\—Ü™XÙZ]™\ŠHH\ØÎŽ˜Ú[›™[

NÂˆ\˜Ú\Ù[]WÜÜÚ][Û—ØØXÚHH›Û™NÂˆ\˜Ú\Ù[]WÚ[™^ØØXÚHH›Û™NÂˆ\˜Ú\Ù[]WÜÜÚ][Û—ÝÛÜšÙ\ˆHÛÛYJÝ\\ŽŽÚ\[]TÜÚ][Û•ÛÜšÙ\ˆÂˆÙ^Nˆ[™[™×ÚÙ^KˆØ[˜Ù[ˆÝŽœÞ[˜ÎŽ\˜ÎŽ›™]ÊÝŽœÞ[˜ÎŽ˜]ÛZXÎŽ]ÛZXÐ›ÛÛŽ›™]Ê˜[ÙJJKˆ™XÙZ]™\ŽˆÛÜšÙ\—Ü™XÙZ]™\‹ˆJNÂˆ\ÜÙ\Jˆ\˜Ú\Ù[]WÚ[™XÙ\×Ù›Ü—Ø[˜[\Ú\Ê	˜ÛÛ^
KŒKˆ›X]Ú[™ÈÝ[YÜÚ][ÛˆÛÜšÙ\ˆXZÙ\ÈH[˜[\Ú\È[™^[™[™È‚ˆ
NÂˆ[YH
ÏHKŒÈŒŒÂˆ][™[™×ÜÚ\\ÈH™[™\—ÚXY\Ü×Ø\Ùœ˜[YWØ]
ˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆ[YKˆ™XÎŽ›™]Ê
KˆšY]ÜÜˆ
NÂˆ\ÜÙ\Jˆ\˜Ú\Ù[]WÜÜÚ][Û—ØØXÚKš\×Û›Û™J
KˆH[^YYÜÚ][ÛˆÛÜšÙ\ˆ\È›ÝX›\ÚYÙ[ÛY]žH‚ˆ
NÂˆ\ÜÙ\Jˆ\˜Ú\Ù[]WÚ[™^ØØXÚKš\×Û›Û™J
KˆH[^YYÜÚ][ÛˆÛÜšÙ\ˆ\È›ÝX›\ÚY]ÈZ\™Y[]H[™^‚ˆ
NÂˆ][™[™×Ý^HÛÛXÝÚXY\Ü×Ý^Ê	œ[™[™×ÜÚ\\ÊNÂˆ\ÜÙ\Jˆ[™[™×Ý^ˆš]\Š
Bˆ˜[žJ^^˜ÛÛZ[œÊ”™\\š[™È\™ÙKXÚ\[]H[™^8 )ˆŠJKˆœ[™[™È[œÙH[™^ÚÝ[™H\ØÛÜÙYÈš\ÚX›H^ÎˆÜ[™[™×Ý^ßH‚ˆ
NÂˆ\ÜÙ\Jˆ[™[™×Ý^š]\Š
K˜[žJ^Âˆ^˜ÛÛZ[œÊˆŠ™\\š[™È[]H[™^8 )ŠH0­ÈNNNH™XXÚX›H[]Y\ÈXÜ›ÜÜÈNNNHÜ^Y\œÈ‹ˆ
BˆJKˆ™Ù[Ù\ÚXÈÝ[[X\žH[™™XXÚX›HÛÝ[ÈÝ^Hš\ÚX›HÚ[H˜[Y\È™\ÛÛ™NˆÜ[™[™×Ý^ßH‚ˆ
NÂˆ][™[™×ØXÝ[ÛœÈH[™[™×Ý^ˆš]\Š
Bˆ™š[\Š^^˜\×ÜÝŠ
HOH”ÚÝÈ^Y\ˆŠBˆ˜ÛÝ[

NÂˆ\ÜÙ\J[™[™×ØXÝ[ÛœÈˆ	‰ˆ[™[™×ØXÝ[ÛœÈL
NÂˆ]š[Ü—Ùš]Ù[]Y\ÈH\˜Ú\Ùš]Ù[]Y\Ë˜ÛÛ™J
NÂˆ]ÈHÛXÚ×ÚXY\Ü×Ýš\ÚX›WÝ^Ø]
ˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆ	›]][YKˆ	œ[™[™×ÜÚ\\Ëˆ”ÚÝÈ^Y\ˆ‹ˆšY]ÜÜˆ
NÂˆ\ÜÙ\Ù\HJˆ\˜Ú\Ùš]Ù[]Y\Ëš[Ü—Ùš]Ù[]Y\Ëˆ™\ØX›Y^Y\ˆ˜]šYØ][Ûˆ]\Ý›ÝÚ[™ÙHHÚ\Ú[HH[™^\È[™[™È‚ˆ
NÂ‚ˆ\˜Ú\Ù[]WÜÜÚ][Û—ÝÛÜšÙ\ˆH›Û™NÂˆ]™\ÛÛ™YÚ[™XÙ\ÈH\˜ØXÚYØÚ\Ù[]WÚ[™XÙ\Ê
NÂˆ\ÜÙ\Ù\HJ™\ÛÛ™YÚ[™XÙ\Ë›[Š
K\˜Ø\ÙK™[]Y\Ë›[Š
JNÂˆ[YH
ÏHKŒÈŒŒÂˆ]™\ÛÛ™YÜÚ\\ÈH™[™\—ÚXY\Ü×Ø\Ùœ˜[YWØ]
ˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆ[YKˆ™XÎŽ›™]Ê
KˆšY]ÜÜˆ
NÂˆ]™\ÛÛ™YÝ^HÛÛXÝÚXY\Ü×Ý^Ê	œ™\ÛÛ™YÜÚ\\ÊNÂˆ\ÜÙ\Jˆ™\ÛÛ™YÝ^ˆš]\Š
Bˆ˜[žJ^^ˆ˜ÛÛZ[œÊÛÛ\]Yœ›ÛHY\[]H0­ÈNNNH™XXÚX›H[]Y\ÈŠJKˆ›ÜšYÚ[ˆ[™ÜÛÙÞHX™[È™\ÛÛ™HY\ˆHÛÜšÙ\ˆ™XÛÛY\È]˜Z[X›H‚ˆ
NÂˆ\ÜÙ\Jˆ\™\ÛÛ™YÝ^ˆš]\Š
Bˆ˜[žJ^^˜ÛÛZ[œÊœ™\\š[™È[]H[™^ŠJBˆ
NÂ‚ˆ]š\œÝÛ^Y\ˆHš[™ÚXY\Ü×Ý^Ü™XÝ
	š[š]X[ŒHÜ0­ÈH[]HŠBˆ™^XÝ
™š\œÝÙ[Ù\ÚXÈ^Y\ˆ\Èš\ÚX›HŠNÂˆ]ØÜ›ÛÜÚ[HYÝZNŽœÜÌŠš\œÝÛ^Y\‹˜Ù[\Š
Kžš\œÝÛ^Y\‹˜Ù[\Š
KžH
ÈŒŒ
NÂˆ]]]Z[H™\ÛÛ™YÜÚ\\ÎÂˆ›ÜˆÜÝ\[ˆ‹ŒÌˆÂˆ[YH
ÏHKŒÈŒŒÂˆZ[H™[™\—ÚXY\Ü×Ø\Ùœ˜[YWØ]
ˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆ[YKˆ™XÈVÂˆYÝZNŽ‘]™[Ž”Ú[\“[Ý™Y
ØÜ›ÛÜÚ[
KˆYÝZNŽ‘]™[Ž“[Ý\ÙUÚY[Âˆ[š]ˆYÝZNŽ“[Ý\ÙUÚY[[š]Ž”Ú[ˆ[NˆYÝZNŽ™XÌŠŒLŒÌŒ
Kˆ[ÙYšY\œÎˆYÝZNŽ“[ÙYšY\œÎŽ™Y˜][

KˆKˆKˆšY]ÜÜˆ
NÂˆYˆš[™ÚXY\Ü×Ý^ÜÚ[
	Z[ŽNNNHÜÈ0­ÈH[]HŠKš\×ÜÛÛYJ
HÂˆœ™XZÎÂˆBˆBˆ\ÜÙ\Jˆš[™ÚXY\Ü×Ý^ÜÚ[
	Z[ŽNNNHÜÈ0­ÈH[]HŠKš\×ÜÛÛYJ
Kˆš\X[^™YÙ[Ù\ÚXÈ›ÝÜÈ]\ÝØÜ›ÛÈHš[˜[Ü‚ˆ
NÂˆ]Z[ØXÝ[ÛœÈHÛÛXÝÚXY\Ü×Ý^Ê	Z[
Bˆš]\Š
Bˆ™š[\Š^^˜\×ÜÝŠ
HOH”ÚÝÈ^Y\ˆŠBˆ˜ÛÝ[

NÂˆ\ÜÙ\JZ[ØXÝ[ÛœÈˆ	‰ˆZ[ØXÝ[ÛœÈL
NÂˆB‚ˆÖÝ\ÝBˆ›ˆÙ[XÝYÚX—Ü[™[Ú[™\×Ú[™™YÝÝ\Ø[™Ü™XÛÜ™×Ø[™ÜYÙ\×Ø[Û™ZYÚ›ÜœÊ
HÂˆ]]]Ø\ÙNˆØ\ÙQš[HBˆÙ\™WÚœÛÛŽŽ™œ›ÛWÜÝŠ[˜ÛYWÜÝˆJ‹‹‹Ùš^\™\ËØÚ\ØÛÜœ™XÝ™\ÜË˜Ø\ÙKšœÛÛˆŠJBˆ™^XÝ
˜ÛÜœ™XÝ™\ÜÈš^\™H\œÙ\ÈŠNÂˆ][]WÝ[\]HHØ\ÙK™[]Y\ÖÌK˜ÛÛ™J
NÂˆ][š×Ý[\]HHØ\ÙK›[šÜÖÌK˜ÛÛ™J
NÂˆØ\ÙK™[]Y\ÈH
‹ŒLÌ
Bˆ›X\
[™^[]HÂˆYˆ]ZYŽ™œ›ÛWÝLLŽ
MŒÌ
È[™^\ÈLLŽ
Kˆ˜[YNˆ›Ü›X]J’Xˆ™ZYÚ›ÜˆÚ[™^Œ_HŠKˆ‹™[]WÝ[\]K˜ÛÛ™J
BˆJBˆ˜ÛÛXÝ

NÂˆ]XˆHØ\ÙK™[]Y\ÖÌKšYÂˆØ\ÙK›[šÜÈH
‹ŒLÌ
Bˆ›X\
[™^Âˆ]\™Ù]HH
È[™^	H
Ø\ÙK™[]Y\Ë›[Š
HHJNÂˆÝ\\ŽŽ“[šÈÂˆœ›ÛNˆX‹ˆÎˆØ\ÙK™[]Y\ÖÝ\™Ù]KšYˆÛÛ›™XÝ[Û—ÚYˆ›Ü›X]J’P‹T‘PÓÔ‘^Ú[™^ŒŸHŠKˆX™[ˆÓÓ•PÕÈ‹š[Ê
Kˆ‹›[š×Ý[\]K˜ÛÛ™J
BˆBˆJBˆ˜ÛÛXÝ

NÂˆ]]]\H\Ž˜]]ÛX][Û—ØÛÛ^
Ø\ÙK‹Ý\ÜÙ[XÝYZX‹[[šÙYY[]Y\Ë˜Ø\ÙKšœÛÛˆŠNÂˆ\œYÙHHÝ\\ŽŽ•ÛÜšÜÜXÙTYÙNŽÚ\Âˆ\œÙ[XÝYHÛÛYJXŠNÂ‚ˆ]ÛÛ^HYÝZNŽÛÛ^Ž™Y˜][

NÂˆ]]]œ˜[YHHYœ˜[YNŽ‘œ˜[YNŽ—Û™]×ÚÚ]\Ý

NÂˆ]šY]ÜÜHYÝZNŽ™XÌŠWÍŒ—ÍŒ
NÂˆ]Ý\YHÝŽ[YNŽ’[œÝ[Ž››ÝÊ
NÂˆ][š]X[Bˆ™[™\—ÚXY\Ü×Ø\Ùœ˜[YWØ]
	˜ÛÛ^	›]]\	›]]œ˜[YKŒ™XÎŽ›™]Ê
KšY]ÜÜ
NÂˆ][š]X[Ùœ˜[YWÛœÈHÝ\Y™[\ÙY

K˜\×Û˜[›ÜÊ
NÂˆš[™ÚXY\Ü×Ý^Ü™XÝ
	š[š]X[“S’ÑQS•UQTÈ0­È^[™ÈØYŠBˆ™^XÝ
œÙ[XÝYXˆ^ÜÙ\ÈH^žH[šÙYY[]HÙXÝ[ÛˆŠNÂˆ\ÜÙ\Ù\HJ\˜Ø\ÙK™[]Y\Ë›[Š
KLÌ
NÂˆ\ÜÙ\Ù\HJ\˜Ø\ÙK›[šÜË›[Š
KLÌ
NÂˆ\ÜÙ\JˆXÛÛXÝÚXY\Ü×Ý^Ê	š[š]X[
Bˆš]\Š
Bˆ˜[žJ^^œÝ\×ÝÚ]
¼'å)HŠJBˆ
NÂˆ\š[ˆJˆ™[œÙHÙ[XÝYZXˆœ˜[YNˆÚ[š]X[Ùœ˜[YWÛœßHœÈ›ÜˆLÈ[]Y\ËLÈ™XÛÜ™ËKNNH[š\]YH™ZYÚ›ÜœÈ‚ˆ
NÂˆ\ÜÙ\Jˆ\›[šÙYÙ[]WÜ[™[ØØXÚKš\×Û›Û™J
Kˆ˜HÛÛ\ÙY[šÙYY[]HÙXÝ[ÛˆÙ\È›ÝØØ[ˆ[™[][ÛœÚ\™XÛÜ™È‚ˆ
NÂˆ\ÜÙ\Jˆ\œÙ[XÝYÚ][WÛ[šÙYÜ™XÛÜ™×ØØXÚKš\×Û›Û™J
Kˆ˜HÛÛ\ÙYÙ[XÝYZ][H\ÝÜžHÙ\È›ÝØØ[ˆ[™[][ÛœÚ\™XÛÜ™È‚ˆ
NÂˆ]]][YHHŒÂˆ]^[œÚ[Û—ÜÝ\YHÝŽ[YNŽ’[œÝ[Ž››ÝÊ
NÂˆÛXÚ×ÚXY\Ü×Ýš\ÚX›WÝ^Ø]
ˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆ	›]][YKˆ	š[š]X[ˆ“S’ÑQS•UQTÈ0­È^[™ÈØY‹ˆšY]ÜÜˆ
NÂˆ[YH
ÏHKŒÈŒŒÂˆ]ÈH™[™\—ÚXY\Ü×Ø\Ùœ˜[YWØ]
ˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆ[YKˆ™XÎŽ›™]Ê
KˆšY]ÜÜˆ
NÂˆ]^[œÚ[Û—ÙXY[™HHÝŽ[YNŽ’[œÝ[Ž››ÝÊ
H
ÈÝŽ[YNŽ‘\˜][ÛŽŽ™œ›ÛWÜÙXÜÊÌ
NÂˆ]]]^[œÚ[Û—Ü›ÙÜ™\Ü×Ùœ˜[Y\ÈH\Ú^™NÂˆ]]]^[œÚ[Û—ÛX^Ùœ˜[YWÛœÈHLLŽÂˆÚ[H\›[šÙYÙ[]WÜ[™[ØØXÚKš\×Û›Û™J
Bˆ\œÙ[XÝYÚ][WÛ[šÙYÜ™XÛÜ™×ØØXÚKš\×Û›Û™J
BˆÂˆ\ÜÙ\JˆÝŽ[YNŽ’[œÝ[Ž››ÝÊ
H^[œÚ[Û—ÙXY[™Kˆ˜˜]ÚY™ZYÚ›ÜˆØØ[ˆ[™ÛÜšÙ\ˆÛÜ[™Èš[š\Ú‚ˆ
NÂˆ[YH
ÏHKŒÈŒŒÂˆ]œ˜[YWÜÝ\YHÝŽ[YNŽ’[œÝ[Ž››ÝÊ
NÂˆ]ÈH™[™\—ÚXY\Ü×Ø\Ùœ˜[YWØ]
ˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆ[YKˆ™XÎŽ›™]Ê
KˆšY]ÜÜˆ
NÂˆ^[œÚ[Û—Ü›ÙÜ™\Ü×Ùœ˜[Y\È
ÏHNÂˆ^[œÚ[Û—ÛX^Ùœ˜[YWÛœÈH^[œÚ[Û—ÛX^Ùœ˜[YWÛœË›X^
œ˜[YWÜÝ\Y™[\ÙY

K˜\×Û˜[›ÜÊ
JNÂˆÝŽ™XYŽœÛY\
ÝŽ[YNŽ‘\˜][ÛŽŽ™œ›ÛWÛZ[\ÊJJNÂˆBˆYˆXÙ™ÈJXY×Ø\ÜÙ\[ÛœÊHÂˆ\ÜÙ\Jˆ^[œÚ[Û—ÛX^Ùœ˜[YWÛœÈM—ÍÌÌˆ›Ü[Z^™YLËÌLÈ™ZYÚ›Üˆ^[œÚ[Ûˆ\]HÛÚÈßHœÈ‹ˆ^[œÚ[Û—ÛX^Ùœ˜[YWÛœÂˆ
NÂˆBˆ\š[ˆJˆ“S’ÑQÔ“ÕÔ×ÌL×ÌLÈÝ[Û\Ï^Î‹ŒßH›ÙÜ™\Ü×Ùœ˜[Y\Ï^ßHX^Ü›ÙÜ™\Ü×Ùœ˜[YWÛ\Ï^Î‹ŒßH‹ˆ^[œÚ[Û—ÜÝ\Y™[\ÙY

K˜\×ÜÙXÜ×Ù

H
ˆWÌŒˆ^[œÚ[Û—Ü›ÙÜ™\Ü×Ùœ˜[Y\Ëˆ^[œÚ[Û—ÛX^Ùœ˜[YWÛœÈ\ÈÈWÌÌŒˆ
NÂˆ[YH
ÏHKŒÈŒŒÂˆ]^[™YH™[™\—ÚXY\Ü×Ø\Ùœ˜[YWØ]
ˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆ[YKˆ™XÎŽ›™]Ê
KˆšY]ÜÜˆ
NÂˆ][šÙYÜ›ÝÜÈH\ˆ›[šÙYÙ[]WÜ[™[ØØXÚBˆ˜\×Ü™YŠ
Bˆ™^XÝ
™^[™[™ÈH[šÙYY[]HÙXÝ[Ûˆ™\\™\È]È›ÝÜÈŠBˆœ›ÝÜÂˆ˜ÛÛ™J
NÂˆ\ÜÙ\Jˆš[™ÚXY\Ü×Ý^ÜÚ[
	™^[™Y“S’ÑQS•UQTÈ0­ÈNNNHŠKš\×ÜÛÛYJ
Kˆ™^[™Y[šÙYY[]HÙXÝ[ÛˆÚÝÜÈHÛÛ\]Y[š\]YK[™ZYÚ›ÜˆÛÝ[‚ˆ
NÂˆ\ÜÙ\Ù\HJ[šÙYÜ›ÝÜË›[Š
KWÎNNJNÂˆ\ÜÙ\Ù\HJ[šÙYÜ›ÝÜËš]\Š
K›X\
›Ýß›ÝËŒÊKœÝ[NŽ\Ú^™OŠ
KLÌ
NÂˆ]Ù[XÝYÚ][WÜ›ÝÜÈH\ˆœÙ[XÝYÚ][WÛ[šÙYÜ™XÛÜ™×ØØXÚBˆ˜\×Ü™YŠ
Bˆ™^XÝ
œÚ\™Y^[œÚ[Ûˆ™\\™\ÈHÙ[XÝYZ][H™XÛÜ™ØXÚHŠBˆœ›ÝÜÂˆ˜ÛÛ™J
NÂˆ\ÜÙ\Ù\HJÙ[XÝYÚ][WÜ›ÝÜË›[Š
KWÎNNJNÂˆ\ÜÙ\Ù\HJˆÙ[XÝYÚ][WÜ›ÝÜÂˆš]\Š
Bˆ›X\
›Ýß›ÝËŒË›[Š
JBˆœÝ[NŽ\Ú^™OŠ
KˆLÌˆ
NÂˆÛXÚ×ÚXY\Ü×Ýš\ÚX›WÝ^Ø]
ˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆ	›]][YKˆ	™^[™Yˆ“S’ÑQS•UQTÈ0­ÈNNNH‹ˆšY]ÜÜˆ
NÂˆ[YH
ÏHKŒÈŒŒÂˆ]Ú\Ü[™[ØÛÛ\ÙYH™[™\—ÚXY\Ü×Ø\Ùœ˜[YWØ]
ˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆ[YKˆ™XÎŽ›™]Ê
KˆšY]ÜÜˆ
NÂˆ][œÜXÝÜ—ÚXY\—ÜÚ[ÈBˆš[™ÚXY\Ü×Ý^ÜÚ[Ê	˜Ú\Ü[™[ØÛÛ\ÙY“S’ÑQS•UQTÈ0­ÈNNNHŠNÂˆ\ÜÙ\J[œÜXÝÜ—ÚXY\—ÜÚ[Ë›[Š
HHŠNÂˆÛXÚ×ÚXY\Ü×ÜÚ[Ø]
ˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆ	›]][YKˆ
š[œÜXÝÜ—ÚXY\—ÜÚ[Âˆ›\Ý

Bˆ™^XÝ
œÙXÛÛ™[šÙYXY\ˆ^\ÝÈŠKˆšY]ÜÜˆ
NÂˆ[YH
ÏHKŒÈŒŒÂˆ]Ù[XÝYÚ][WÙ^[™YH™[™\—ÚXY\Ü×Ø\Ùœ˜[YWØ]
ˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆ[YKˆ™XÎŽ›™]Ê
KˆšY]ÜÜˆ
NÂˆ\ÜÙ\Jˆš[™ÚXY\Ü×Ý^ÜÚ[
	œÙ[XÝYÚ][WÙ^[™Y“S’ÑQS•UQTÈ0­ÈNNNHŠKš\×ÜÛÛYJ
Bˆ
NÂˆ\ÜÙ\Jˆš[™ÚXY\Ü×Ý^ÜÚ[
	œÙ[XÝYÚ][WÙ^[™Y“™ZYÚ›ÜœÈx $ÌHÙˆNNNHŠKš\×ÜÛÛYJ
KˆHÙ[XÝYZ][H[œÜXÝÜˆYÚ[˜]\È[œÙH™ZYÚ›Üˆ\ÝÈ‚ˆ
NÂˆ\ÜÙ\Ù\HJÝ\\ŽŽ›[šÙYÙ[]WÜYÙWÜ˜[™ÙJWÎNNKJK‹ŒJNÂˆ]™^ÜYÙWÜÚ[ÈHš[™ÚXY\Ü×Ý^ÜÚ[Ê	œÙ[XÝYÚ][WÙ^[™Y“™^ŠNÂˆ\ÜÙ\J[™^ÜYÙWÜÚ[Ëš\×Ù[\J
JNÂˆÛXÚ×ÚXY\Ü×ÜÚ[Ø]
ˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆ	›]][YKˆ
›™^ÜYÙWÜÚ[Âˆ›\Ý

Bˆ™^XÝ
œÙ[XÝY[œÜXÝÜˆ™^]ÛˆŠKˆšY]ÜÜˆ
NÂˆ[YH
ÏHKŒÈŒŒÂˆ]Ù[XÝYÚ][WÛ™^ÜYÙHH™[™\—ÚXY\Ü×Ø\Ùœ˜[YWØ]
ˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆ[YKˆ™XÎŽ›™]Ê
KˆšY]ÜÜˆ
NÂˆ\ÜÙ\Jˆš[™ÚXY\Ü×Ý^ÜÚ[
	œÙ[XÝYÚ][WÛ™^ÜYÙK“™ZYÚ›ÜœÈ¸ $ÍLÙˆNNNHŠKš\×ÜÛÛYJ
KˆœÙ[XÝYZ][H™ZYÚ›ÜˆYÚ[™È™XXÚ\ÈH™^H›ÝÜÈ‚ˆ
NÂˆ\ÜÙ\Ù\HJˆÛÛ^™]J]_Âˆ]K™Ù]Ý[\Ž\Ú^™OŠYÝZNŽ’YŽ›™]Ê
œÙ[XÝYÚ][WÛ[šÙYÜYÙH‹XŠJJBˆJKˆÛÛYJJKˆHÙ[XÝYZ][H[œÜXÝÜˆÝÜ™\È]ÈÝÛˆ™ZYÚ›ÜˆYÙH‚ˆ
NÂˆ]]]ØXÚYÙœ˜[YWÜØ[\\ÈH™XÎŽ›™]Ê
NÂˆ›ÜˆÈ[ˆ‹HÂˆ]Ý\YHÝŽ[YNŽ’[œÝ[Ž››ÝÊ
NÂˆ[YH
ÏHKŒÈŒŒÂˆ]Ú\\ÈH™[™\—ÚXY\Ü×Ø\Ùœ˜[YWØ]
ˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆ[YKˆ™XÎŽ›™]Ê
KˆšY]ÜÜˆ
NÂˆØXÚYÙœ˜[YWÜØ[\\Ëœ\Ú
Ý\Y™[\ÙY

K˜\×Û˜[›ÜÊ
JNÂˆ\ÜÙ\Jš[™ÚXY\Ü×Ý^ÜÚ[
	œÚ\\Ë“S’ÑQS•UQTÈ0­ÈNNNHŠKš\×ÜÛÛYJ
JNÂˆ\ÜÙ\JÝŽœÞ[˜ÎŽ\˜ÎŽœ—Ù\Jˆ	›[šÙYÜ›ÝÜËˆ	˜\›[šÙYÙ[]WÜ[™[ØØXÚBˆ˜\×Ü™YŠ
Bˆ™^XÝ
™Ü˜\\ÝX›H™\Z[™]Z[œÈ[šÙY›ÝÜÈŠBˆœ›ÝÜÂˆ
JNÂˆBˆØXÚYÙœ˜[YWÜØ[\\ËœÛÜÝ[œÝX›J
NÂˆ\š[ˆJˆ™[œÙHÙ[XÝYZXˆØXÚYœ˜[YHYYX[ŽˆßHœÈ‹ˆØXÚYÙœ˜[YWÜØ[\\ÖØØXÚYÙœ˜[YWÜØ[\\Ë›[Š
HÈ—Bˆ
NÂˆ\š[˜[Y]WÛ™]ÛÜš×ÙÜ›Ý\Ê
NÂˆ\ÜÙ\J\›[šÙYÙ[]WÜ[™[ØØXÚKš\×Û›Û™J
JNÂˆ\ÜÙ\J\œÙ[XÝYÚ][WÛ[šÙYÜ™XÛÜ™×ØØXÚKš\×Û›Û™J
JNÂˆ]™XZ[Ü›ÝÜÈH\›[šÙYÙ[]WÜ[™[Ü›ÝÜÊXŠNÂˆ\ÜÙ\Ù\HJ™XZ[Ü›ÝÜË›[Š
KWÎNNJNÂˆ\ÜÙ\Ù\HJ™XZ[Ü›ÝÜË˜\×Ü™YŠ
K[šÙYÜ›ÝÜË˜\×Ü™YŠ
JNÂˆ\ÜÙ\J\ÝŽœÞ[˜ÎŽ\˜ÎŽœ—Ù\J	›[šÙYÜ›ÝÜË	œ™XZ[Ü›ÝÜÊJNÂˆ]™XZ[ÜÙ[XÝYÚ][WÜ›ÝÜÈH\œÙ[XÝYÚ][WÛ[šÙYÜ™XÛÜ™ÊXŠNÂˆ\ÜÙ\Ù\HJ™XZ[ÜÙ[XÝYÚ][WÜ›ÝÜË›[Š
KWÎNNJNÂˆ\ÜÙ\Ù\HJˆ™XZ[ÜÙ[XÝYÚ][WÜ›ÝÜË˜\×Ü™YŠ
KˆÙ[XÝYÚ][WÜ›ÝÜË˜\×Ü™YŠ
Bˆ
NÂˆ\ÜÙ\J\ÝŽœÞ[˜ÎŽ\˜ÎŽœ—Ù\Jˆ	œÙ[XÝYÚ][WÜ›ÝÜËˆ	œ™XZ[ÜÙ[XÝYÚ][WÜ›ÝÜÂˆ
JNÂ‚ˆ\ÜÙ\Ù\HJÝ\\ŽŽ›[šÙYÙ[]WÜYÙWÜ˜[™ÙJWÎNNKJK‹ŒJNÂˆ\ÜÙ\Ù\HJÝ\\ŽŽ›[šÙYÙ[]WÜYÙWÜ˜[™ÙJWÎNNKKJKK‹L
NÂˆ\ÜÙ\Ù\HJˆÝ\\ŽŽ›[šÙYÙ[]WÜYÙWÜ˜[™ÙJWÎNNKÎNKJKˆWÎMÍK‹ŽWÎNNBˆ
NÂˆ\ÜÙ\Ù\HJˆÝ\\ŽŽ›[šÙYÙ[]WÜYÙWÜ˜[™ÙJWÎNNK\Ú^™NŽ“PVJKˆWÎMÍK‹ŽWÎNNBˆ
NÂˆ\ÜÙ\Ù\HJÝ\\ŽŽ›[šÙYÙ[]WÜYÙWÜ˜[™ÙJJK‹Œ
NÂˆB‚ˆÖÝ\ÝBˆ›ˆ›Þ[Z]WÙ[]WÛ˜[YWÚ[™^Ú\×Ü™]\ÙYØ[™Ú[˜[Y]YÝÚ]ÙÜ˜\

HÂˆ]]]Ø\ÙNˆØ\ÙQš[HBˆÙ\™WÚœÛÛŽŽ™œ›ÛWÜÝŠ[˜ÛYWÜÝˆJ‹‹‹Ùš^\™\ËØÚ\ØÛÜœ™XÝ™\ÜË˜Ø\ÙKšœÛÛˆŠJBˆ™^XÝ
˜ÛÜœ™XÝ™\ÜÈš^\™H\œÙ\ÈŠNÂˆ][]WÚYHØ\ÙK™[]Y\ÖÌKšYÂˆ]]]\H\Ž˜]]ÛX][Û—ØÛÛ^
Ø\ÙK˜ÛÛ™J
K‹Ý\Ü›Þ[Z]K[˜[YKXØXÚK˜Ø\ÙKšœÛÛˆŠNÂ‚ˆ]š\œÝH\œ›Þ[Z]WÙ[]WÛ˜[Y\Ê
NÂˆ]ÙXÛÛ™H\œ›Þ[Z]WÙ[]WÛ˜[Y\Ê
NÂˆ\ÜÙ\JÝŽœÞ[˜ÎŽ\˜ÎŽœ—Ù\J	™š\œÝ	œÙXÛÛ™
JNÂˆ\ÜÙ\Ù\HJˆš\œÝ™Ù]
	™[]WÚY
K›X\

˜[YKÊ_˜[YK˜\×ÜÝŠ
JKˆÛÛYJØ\ÙK™[]Y\ÖÌK›˜[YK˜\×ÜÝŠ
JBˆ
NÂ‚ˆØ\ÙK™[]Y\ÖÌK›˜[YHH•\]Y[™^Y˜[YH‹š[Ê
NÂˆ\˜Ø\ÙHHØ\ÙNÂˆ\š[˜[Y]WÛ™]ÛÜš×ÙÜ›Ý\Ê
NÂˆ]™XZ[H\œ›Þ[Z]WÙ[]WÛ˜[Y\Ê
NÂˆ\ÜÙ\J\ÝŽœÞ[˜ÎŽ\˜ÎŽœ—Ù\J	™š\œÝ	œ™XZ[
JNÂˆ\ÜÙ\Ù\HJˆ™XZ[™Ù]
	™[]WÚY
K›X\

˜[YKÊ_˜[YK˜\×ÜÝŠ
JKˆÛÛYJ•\]Y[™^Y˜[YHŠBˆ
NÂˆB‚ˆÖÝ\ÝBˆ›ˆœšYÙWÜ™XÛÜ™Ú[™^Ú[™\×Ú[™™YÝÝ\Ø[™ÚX—Û[šÜ×Ø[™Ú[˜[Y]\Ê
HÂˆ]]]Ø\ÙNˆØ\ÙQš[HBˆÙ\™WÚœÛÛŽŽ™œ›ÛWÜÝŠ[˜ÛYWÜÝˆJ‹‹‹Ùš^\™\ËØÚ\ØÛÜœ™XÝ™\ÜË˜Ø\ÙKšœÛÛˆŠJBˆ™^XÝ
˜ÛÜœ™XÝ™\ÜÈš^\™H\œÙ\ÈŠNÂˆ][]WÝ[\]HHØ\ÙK™[]Y\ÖÌK˜ÛÛ™J
NÂˆ][š×Ý[\]HHØ\ÙK›[šÜÖÌK˜ÛÛ™J
NÂˆØ\ÙK™[]Y\ÈH
‹ŒLÌ
Bˆ›X\
[™^[]HÂˆYˆ]ZYŽ™œ›ÛWÝLLŽ
NÌ
È[™^\ÈLLŽ
Kˆ˜[YNˆ›Ü›X]JœšYÙH™ZYÚ›ÜˆÚ[™^Œ_HŠKˆ‹™[]WÝ[\]K˜ÛÛ™J
BˆJBˆ˜ÛÛXÝ

NÂˆ]XˆHØ\ÙK™[]Y\ÖÌKšYÂˆØ\ÙK›[šÜÈH
‹ŒLÌ
Bˆ›X\
[™^Âˆ]\™Ù]HH
È[™^	H
Ø\ÙK™[]Y\Ë›[Š
HHJNÂˆÝ\\ŽŽ“[šÈÂˆœ›ÛNˆX‹ˆÎˆØ\ÙK™[]Y\ÖÝ\™Ù]KšYˆÛÛ›™XÝ[Û—ÚYˆ›Ü›X]J”’QÑKT‘PÓÔ‘^Ú[™^ŒŸHŠKˆ‹›[š×Ý[\]K˜ÛÛ™J
BˆBˆJBˆ˜ÛÛXÝ

NÂˆ]]]\H\Ž˜]]ÛX][Û—ØÛÛ^
Ø\ÙK‹Ý\ØœšYÙK\™XÛÜ™Z[™^˜Ø\ÙKšœÛÛˆŠNÂ‚ˆ]š\œÝH\˜œšYÙWÚ[˜ÚY[Ü™XÛÜ™Ú[™XÙ\ÊXŠNÂˆ]ÙXÛÛ™H\˜œšYÙWÚ[˜ÚY[Ü™XÛÜ™Ú[™XÙ\ÊXŠNÂˆ\ÜÙ\Ù\HJš\œÝ›[Š
KLÌ
NÂˆ\ÜÙ\JÝŽœÞ[˜ÎŽ\˜ÎŽœ—Ù\J	™š\œÝ	œÙXÛÛ™
JNÂ‚ˆ\˜Ø\ÙK›[šÜËœÜ

NÂˆ\š[˜[Y]WÛ™]ÛÜš×ÙÜ›Ý\Ê
NÂˆ]™XZ[H\˜œšYÙWÚ[˜ÚY[Ü™XÛÜ™Ú[™XÙ\ÊXŠNÂˆ\ÜÙ\Ù\HJ™XZ[›[Š
KNWÎNNJNÂˆ\ÜÙ\J\ÝŽœÞ[˜ÎŽ\˜ÎŽœ—Ù\J	™š\œÝ	œ™XZ[
JNÂˆB‚ˆÖÝ\ÝBˆ›ˆ]ÜZ\—Ü™XÛÜ™Ú[™^Ú[™\×Ú[™™YÝÝ\Ø[™Ü\˜[[Û[šÜ×Ø[™Ú[˜[Y]\Ê
HÂˆ]]]Ø\ÙNˆØ\ÙQš[HBˆÙ\™WÚœÛÛŽŽ™œ›ÛWÜÝŠ[˜ÛYWÜÝˆJ‹‹‹Ùš^\™\ËØÚ\ØÛÜœ™XÝ™\ÜË˜Ø\ÙKšœÛÛˆŠJBˆ™^XÝ
˜ÛÜœ™XÝ™\ÜÈš^\™H\œÙ\ÈŠNÂˆ][]WÝ[\]HHØ\ÙK™[]Y\ÖÌK˜ÛÛ™J
NÂˆ][š×Ý[\]HHØ\ÙK›[šÜÖÌK˜ÛÛ™J
NÂˆØ\ÙK™[]Y\ÈH
‹ŒLÌ
Bˆ›X\
[™^[]HÂˆYˆ]ZYŽ™œ›ÛWÝLLŽ
WÌÌ
È[™^\ÈLLŽ
Kˆ˜[YNˆ›Ü›X]J”][™Ú[Ú[™^Œ_HŠKˆ‹™[]WÝ[\]K˜ÛÛ™J
BˆJBˆ˜ÛÛXÝ

NÂˆ]œ›ÛHHØ\ÙK™[]Y\ÖÌKšYÂˆ]ÈHØ\ÙK™[]Y\ÖÌWKšYÂˆØ\ÙK›[šÜÈH
‹ŒLÌ
Bˆ›X\
[™^Ý\\ŽŽ“[šÈÂˆœ›ÛNˆYˆ[™^	HˆOHÈœ›ÛHH[ÙHÈÈKˆÎˆYˆ[™^	HˆOHÈÈH[ÙHÈœ›ÛHKˆÛÛ›™XÝ[Û—ÚYˆ›Ü›X]J”UT‘PÓÔ‘^Ú[™^ŒŸHŠKˆ‹›[š×Ý[\]K˜ÛÛ™J
BˆJBˆ˜ÛÛXÝ

NÂˆ]]]\H\Ž˜]]ÛX][Û—ØÛÛ^
Ø\ÙK‹Ý\Ü]\Z\‹Z[™^˜Ø\ÙKšœÛÛˆŠNÂ‚ˆ]š\œÝH\œ]ÜZ\—Ü™XÛÜ™Ú[™XÙ\Ê
NÂˆ]ÙXÛÛ™H\œ]ÜZ\—Ü™XÛÜ™Ú[™XÙ\Ê
NÂˆ]Z\ˆHÝ\\ŽŽ›Ü™\™YÙ[]WÜZ\Šœ›ÛKÊNÂˆ][™XÙ\ÈHš\œÝ™Ù]
	œZ\ŠK™^XÝ
œ\˜[[[™Ú[Z\ˆ[™^YŠNÂˆ\ÜÙ\Ù\HJ[™XÙ\Ë›[Š
KLÌ
NÂˆ\ÜÙ\Ù\HJ[™XÙ\ÖÌK
NÂˆ\ÜÙ\JÝŽœÞ[˜ÎŽ\˜ÎŽœ—Ù\J	™š\œÝ	œÙXÛÛ™
JNÂ‚ˆ\˜Ø\ÙK›[šÜËœÜ

NÂˆ\š[˜[Y]WÛ™]ÛÜš×ÙÜ›Ý\Ê
NÂˆ]™XZ[H\œ]ÜZ\—Ü™XÛÜ™Ú[™XÙ\Ê
NÂˆ\ÜÙ\Ù\HJˆ™XZ[™Ù]
	œZ\ŠK™^XÝ
œZ\ˆ™[XZ[œÈ[™^YŠK›[Š
KˆNWÎNNBˆ
NÂˆ\ÜÙ\J\ÝŽœÞ[˜ÎŽ\˜ÎŽœ—Ù\J	™š\œÝ	œ™XZ[
JNÂˆB‚ˆÖÝ\ÝBˆ›ˆ]Ü™XÛÜ™Ú[œÜXÝÜ—Ø›Ý[™×Ú[™™YÝÝ\Ø[™Ü\˜[[Ü›ÝÜÊ
HÂˆ]]]Ø\ÙNˆØ\ÙQš[HBˆÙ\™WÚœÛÛŽŽ™œ›ÛWÜÝŠ[˜ÛYWÜÝˆJ‹‹‹Ùš^\™\ËØÚ\ØÛÜœ™XÝ™\ÜË˜Ø\ÙKšœÛÛˆŠJBˆ™^XÝ
˜ÛÜœ™XÝ™\ÜÈš^\™H\œÙ\ÈŠNÂˆ][]WÝ[\]HHØ\ÙK™[]Y\ÖÌK˜ÛÛ™J
NÂˆ][š×Ý[\]HHØ\ÙK›[šÜÖÌK˜ÛÛ™J
NÂˆØ\ÙK™[]Y\ÈH
‹ŒLÌ
Bˆ›X\
[™^[]HÂˆYˆ]ZYŽ™œ›ÛWÝLLŽ
WÌNÌ
È[™^\ÈLLŽ
Kˆ˜[YNˆ›Ü›X]J”]RH[™Ú[Ú[™^Œ_HŠKˆ‹™[]WÝ[\]K˜ÛÛ™J
BˆJBˆ˜ÛÛXÝ

NÂˆ]œ›ÛHHØ\ÙK™[]Y\ÖÌKšYÂˆ]]]Ø\ÙWÜ]H™XÈVÙœ›ÛWNÂˆØ\ÙWÜ]™^[™
ˆØ\ÙK™[]Y\Âˆš]\Š
BˆœÚÚ\
JBˆZÙJŒŠBˆ›X\
[]_[]KšY
Kˆ
NÂˆ]]][šÜÈH™XÎŽÚ]ØØ\XÚ]JLÌ
NÂˆ›ÜˆÝ\[ˆ‹˜Ø\ÙWÜ]›[Š
HHHÂˆ[šÜËœ\Ú
Ý\\ŽŽ“[šÈÂˆœ›ÛNˆØ\ÙWÜ]ÜÝ\KˆÎˆØ\ÙWÜ]ÜÝ\
ÈWKˆÛÛ›™XÝ[Û—ÚYˆ›Ü›X]J”UURKTÕT^ÜÝ\ŒŸKUU‘T”ÑQŠKˆ‹›[š×Ý[\]K˜ÛÛ™J
BˆJNÂˆBˆ›Üˆ[™^[ˆ‹ŒLÌH[šÜË›[Š
HÂˆ[šÜËœ\Ú
Ý\\ŽŽ“[šÈÂˆœ›ÛNˆYˆ[™^	HˆOHÈœ›ÛHH[ÙHÈØ\ÙWÜ]ÌWHKˆÎˆYˆ[™^	HˆOHÈØ\ÙWÜ]ÌWHH[ÙHÈœ›ÛHKˆÛÛ›™XÝ[Û—ÚYˆ›Ü›X]J”UURKT‘PÓÔ‘^Ú[™^ŒŸHŠKˆ‹›[š×Ý[\]K˜ÛÛ™J
BˆJNÂˆBˆØ\ÙK›[šÜÈH[šÜÎÂˆ]]]\H\Ž˜]]ÛX][Û—ØÛÛ^
Ø\ÙK‹Ý\Ü]\™XÛÜ™]ZK˜Ø\ÙKšœÛÛˆŠNÂˆ\œYÙHHÝ\\ŽŽ•ÛÜšÜÜXÙTYÙNŽÚ\Âˆ\œ]Ü™\Ý[HØ\ÙWÜ]Âˆ\œ]Û[š×Ü™\Ý[H
‹˜\œ]Ü™\Ý[›[Š
HHJK˜ÛÛXÝ

NÂˆ]ÛÛ^HYÝZNŽÛÛ^Ž™Y˜][

NÂˆ]]]œ˜[YHHYœ˜[YNŽ‘œ˜[YNŽ—Û™]×ÚÚ]\Ý

NÂˆ]šY]ÜÜHYÝZNŽ™XÌŠWÍŒÌŒ
NÂˆ][š]X[Bˆ™[™\—ÚXY\Ü×Ø\Ùœ˜[YWØ]
	˜ÛÛ^	›]]\	›]]œ˜[YKŒ™XÎŽ›™]Ê
KšY]ÜÜ
NÂˆ]ÙXÝ[ÛˆHš[™ÚXY\Ü×Ý^ÜÚ[
	š[š]X[ÛÛ›™XÝ[Ûˆ™XÛÜ™È›ÜˆŒˆ]Ý\ÈŠBˆ™^XÝ
œ]™XÛÜ™ÈÙXÝ[Ûˆ\Èš\ÚX›HŠNÂˆ™[™\—ÚXY\Ü×Ø\Ùœ˜[YWØ]
ˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆKŒÈŒŒˆ™XÈVÂˆYÝZNŽ‘]™[Ž”Ú[\“[Ý™Y
ÙXÝ[ÛŠKˆYÝZNŽ‘]™[Ž”Ú[\]ÛˆÂˆÜÎˆÙXÝ[Û‹ˆ]ÛŽˆYÝZNŽ”Ú[\]ÛŽŽ”š[X\žKˆ™\ÜÙYˆYKˆ[ÙYšY\œÎˆYÝZNŽ“[ÙYšY\œÎŽ™Y˜][

KˆKˆKˆšY]ÜÜˆ
NÂˆ™[™\—ÚXY\Ü×Ø\Ùœ˜[YWØ]
ˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆ‹ŒÈŒŒˆ™XÈVÙYÝZNŽ‘]™[Ž”Ú[\]ÛˆÂˆÜÎˆÙXÝ[Û‹ˆ]ÛŽˆYÝZNŽ”Ú[\]ÛŽŽ”š[X\žKˆ™\ÜÙYˆ˜[ÙKˆ[ÙYšY\œÎˆYÝZNŽ“[ÙYšY\œÎŽ™Y˜][

KˆWKˆšY]ÜÜˆ
NÂˆ]]][YHH‹ŒÈŒŒÂˆ]^[™YHØÜ›ÛÚXY\Ü×Ý[[Ý^Ø]
ˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆ	›]][YKˆ”ÕTH0­È]RH[™Ú[‹ˆYÝZNŽœÜÌŠWÌÌŒŒŒ
Kˆ
NÂˆ]Ý\ÚXY\ˆHš[™ÚXY\Ü×Ý^ÜÚ[
	™^[™Y”ÕTH0­È]RH[™Ú[ŠBˆ™^XÝ
š\ÚX›H]Ý\\ÈHÛXÚÈ\™Ù]ŠNÂˆ™[™\—ÚXY\Ü×Ø\Ùœ˜[YWØ]
ˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆ[YH
ÈKŒÈŒŒˆ™XÈVÂˆYÝZNŽ‘]™[Ž”Ú[\“[Ý™Y
Ý\ÚXY\ŠKˆYÝZNŽ‘]™[Ž”Ú[\]ÛˆÂˆÜÎˆÝ\ÚXY\‹ˆ]ÛŽˆYÝZNŽ”Ú[\]ÛŽŽ”š[X\žKˆ™\ÜÙYˆYKˆ[ÙYšY\œÎˆYÝZNŽ“[ÙYšY\œÎŽ™Y˜][

KˆKˆKˆšY]ÜÜˆ
NÂˆ]Ü[™YH™[™\—ÚXY\Ü×Ø\Ùœ˜[YWØ]
ˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆ[YH
È‹ŒÈŒŒˆ™XÈVÙYÝZNŽ‘]™[Ž”Ú[\]ÛˆÂˆÜÎˆÝ\ÚXY\‹ˆ]ÛŽˆYÝZNŽ”Ú[\]ÛŽŽ”š[X\žKˆ™\ÜÙYˆ˜[ÙKˆ[ÙYšY\œÎˆYÝZNŽ“[ÙYšY\œÎŽ™Y˜][

KˆWKˆšY]ÜÜˆ
NÂˆ[YH
ÏH‹ŒÈŒŒÂˆ]^ÈHÛÛXÝÚXY\Ü×Ý^Ê	›Ü[™Y
NÂˆ\ÜÙ\J^Ëš]\Š
K˜[žJ^^OH”ð®ÈŠJNÂˆ\ÜÙ\J^Ëš]\Š
K˜[žJ^^OH”°®ÈŠJNÂˆ\ÜÙ\Jˆ^Âˆš]\Š
Bˆ˜[žJ^^˜ÛÛZ[œÊ”™XÛÜ™Èx $ÌLÙˆNNMÎHŠJBˆ
NÂˆ]š\ÚX›WÜ™XÛÜ™Ù]Z[ÈH^Âˆš]\Š
Bˆ™š[\Š^^˜ÛÛZ[œÊ’QUURKT‘PÓÔ‘HŠJBˆ˜ÛÝ[

NÂˆ\ÜÙ\Jˆš\ÚX›WÜ™XÛÜ™Ù]Z[ÈHLˆH][œÜXÝÜˆÚÝ[[Z]›È[Ü™H[ˆÛ™H™XÛÜ™YÙNÈÛÝÝš\ÚX›WÜ™XÛÜ™Ù]Z[ßH‚ˆ
NÂ‚ˆ]™XÛÜ™ÜYÙWÚYHYÝZNŽ’YŽ›™]Ê
œ]Ü™XÛÜ™ÜYÙH‹\˜Ø\ÙK˜XÝ]™WØÚ\ÚY
JNÂˆÛÛ^™]WÛ]]
]_]Kš[œÙ\Ý[\
™XÛÜ™ÜYÙWÚYWÎNMÝ\Ú^™JJNÂˆ[YH
ÏHKŒÈŒŒÂˆ]\ÝÜ™XÛÜ™ÜYÙHH™[™\—ÚXY\Ü×Ø\Ùœ˜[YWØ]
ˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆ[YKˆ™XÎŽ›™]Ê
KˆšY]ÜÜˆ
NÂˆ]\ÝÜ™XÛÜ™ÜYÙWÝ^ÈHÛÛXÝÚXY\Ü×Ý^Ê	›\ÝÜ™XÛÜ™ÜYÙJNÂˆ\ÜÙ\Jˆ\ÝÜ™XÛÜ™ÜYÙWÝ^Âˆš]\Š
Bˆ˜[žJ^^˜ÛÛZ[œÊ”™XÛÜ™ÈNNMÌx $ÎNNMÎHÙˆNNMÎHŠJKˆ[™^XÝY\Ý™XÛÜ™YÙNˆÛ\ÝÜ™XÛÜ™ÜYÙWÝ^ÎßH‚ˆ
NÂˆ]\ÝÜ™XÛÜ™Ü›ÝÈHØÜ›ÛÚXY\Ü×Ý[[Ý^Ø]
ˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆ	›]][YKˆ”UURKT‘PÓÔ‘LNNMÍÈ‹ˆYÝZNŽœÜÌŠWÌÌŒŒŒ
Kˆ
NÂˆ\ÜÙ\JˆÛÛXÝÚXY\Ü×Ý^Ê	›\ÝÜ™XÛÜ™Ü›ÝÊBˆš]\Š
Bˆ˜[žJ^^˜ÛÛZ[œÊ”UURKT‘PÓÔ‘LNNMÍÈŠJBˆ
NÂˆ]Ý\ÜYÙWÚYHYÝZNŽ’YŽ›™]Ê
œ]Ü™XÛÜ™ÜÝ\ÜYÙH‹\˜Ø\ÙK˜XÝ]™WØÚ\ÚY
JNÂˆÛÛ^™]WÛ]]
]_]Kš[œÙ\Ý[\
Ý\ÜYÙWÚY\Ú^™JJNÂˆ[YH
ÏHKŒÈŒŒÂˆ]š[˜[ÜÝ\ÜYÙHH™[™\—ÚXY\Ü×Ø\Ùœ˜[YWØ]
ˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆ[YKˆ™XÎŽ›™]Ê
KˆšY]ÜÜˆ
NÂˆ]š[˜[ÜÝ\Ý^ÈHÛÛXÝÚXY\Ü×Ý^Ê	™š[˜[ÜÝ\ÜYÙJNÂˆ\ÜÙ\Jˆš[˜[ÜÝ\Ý^Âˆš]\Š
Bˆ˜[žJ^^˜ÛÛZ[œÊ”Ý\ÈŒx $ÌŒˆÙˆŒˆŠJBˆ
NÂˆ\ÜÙ\Jˆš[˜[ÜÝ\Ý^Âˆš]\Š
Bˆ˜[žJ^^˜ÛÛZ[œÊ”ÕTŒˆ0­È]RH[™Ú[ŒHŠJBˆ
NÂˆB‚ˆÖÝ\ÝBˆ›ˆœšYÙWÜ™XÛÜ™Ü›Ý×Û^[Ý]Ù[Z]×Ýš\ÚX›WÚXY\Ü×Ú][\Ê
HÂˆ]]]Ø\ÙNˆØ\ÙQš[HBˆÙ\™WÚœÛÛŽŽ™œ›ÛWÜÝŠ[˜ÛYWÜÝˆJ‹‹‹Ùš^\™\ËØÚ\ØÛÜœ™XÝ™\ÜË˜Ø\ÙKšœÛÛˆŠJBˆ™^XÝ
˜ÛÜœ™XÝ™\ÜÈš^\™H\œÙ\ÈŠNÂˆ][]WÝ[\]HHØ\ÙK™[]Y\ÖÌK˜ÛÛ™J
NÂˆ][š×Ý[\]HHØ\ÙK›[šÜÖÌK˜ÛÛ™J
NÂˆØ\ÙK™[]Y\ÈH
‹ŒLÌ
Bˆ›X\
[™^[]HÂˆYˆ]ZYŽ™œ›ÛWÝLLŽ
NLÌ
È[™^\ÈLLŽ
Kˆ˜[YNˆ›Ü›X]JœšYÙHRH™ZYÚ›ÜˆÚ[™^Œ_HŠKˆ‹™[]WÝ[\]K˜ÛÛ™J
BˆJBˆ˜ÛÛXÝ

NÂˆ]XˆHØ\ÙK™[]Y\ÖÌKšYÂˆØ\ÙK›[šÜÈH
‹ŒLÌ
Bˆ›X\
[™^Âˆ]\™Ù]HH
È[™^	H
Ø\ÙK™[]Y\Ë›[Š
HHJNÂˆÝ\\ŽŽ“[šÈÂˆœ›ÛNˆX‹ˆÎˆØ\ÙK™[]Y\ÖÝ\™Ù]KšYˆÛÛ›™XÝ[Û—ÚYˆ›Ü›X]J”’QÑKURKT‘PÓÔ‘^Ú[™^ŒŸHŠKˆ‹›[š×Ý[\]K˜ÛÛ™J
BˆBˆJBˆ˜ÛÛXÝ

NÂˆ]]]\H\Ž˜]]ÛX][Û—ØÛÛ^
Ø\ÙK‹Ý\ØœšYÙK\™XÛÜ™]ZK˜Ø\ÙKšœÛÛˆŠNÂˆ\œYÙHHÝ\\ŽŽ•ÛÜšÜÜXÙTYÙNŽÚ\Âˆ\›™]ÛÜš×ØœšYÙ\ÈHÛÛYJÝŽœÞ[˜ÎŽ\˜ÎŽ›™]Ê™XÈVÊX‹WÎNNJWJJNÂˆ]ÛÛ^HYÝZNŽÛÛ^Ž™Y˜][

NÂˆ]]]œ˜[YHHYœ˜[YNŽ‘œ˜[YNŽ—Û™]×ÚÚ]\Ý

NÂˆ]šY]ÜÜHYÝZNŽ™XÌŠWÍŒÌŒ
NÂˆ][š]X[Bˆ™[™\—ÚXY\Ü×Ø\Ùœ˜[YWØ]
	˜ÛÛ^	›]]\	›]]œ˜[YKŒ™XÎŽ›™]Ê
KšY]ÜÜ
NÂˆ]Ú[Hš[™ÚXY\Ü×Ý^ÜÚ[
	š[š]X[’[œÜXÝÛÛ›™XÝ[Ûˆ™XÛÜ™ÈŠBˆ™^XÝ
˜œšYÙH]Z[XY\ˆ\Èš\ÚX›HŠNÂˆ™[™\—ÚXY\Ü×Ø\Ùœ˜[YWØ]
ˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆKŒÈŒŒˆ™XÈVÂˆYÝZNŽ‘]™[Ž”Ú[\“[Ý™Y
Ú[
KˆYÝZNŽ‘]™[Ž”Ú[\]ÛˆÂˆÜÎˆÚ[ˆ]ÛŽˆYÝZNŽ”Ú[\]ÛŽŽ”š[X\žKˆ™\ÜÙYˆYKˆ[ÙYšY\œÎˆYÝZNŽ“[ÙYšY\œÎŽ™Y˜][

KˆKˆKˆšY]ÜÜˆ
NÂˆ]]]^[™YH™[™\—ÚXY\Ü×Ø\Ùœ˜[YWØ]
ˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆ‹ŒÈŒŒˆ™XÈVÙYÝZNŽ‘]™[Ž”Ú[\]ÛˆÂˆÜÎˆÚ[ˆ]ÛŽˆYÝZNŽ”Ú[\]ÛŽŽ”š[X\žKˆ™\ÜÙYˆ˜[ÙKˆ[ÙYšY\œÎˆYÝZNŽ“[ÙYšY\œÎŽ™Y˜][

KˆWKˆšY]ÜÜˆ
NÂˆ]ØÜ›ÛÜÚ[\ˆHYÝZNŽœÜÌŠWÌÌŒŒŒ
NÂˆ›ÜˆÝ\[ˆ‹ŒLˆÂˆ]\×Ü™XÛÜ™HÛÛXÝÚXY\Ü×Ý^Ê	™^[™Y
Bˆš]\Š
Bˆ˜[žJ^^˜ÛÛZ[œÊ’Q”’QÑKURKT‘PÓÔ‘HŠJNÂˆYˆ\×Ü™XÛÜ™Âˆœ™XZÎÂˆBˆ^[™YH™[™\—ÚXY\Ü×Ø\Ùœ˜[YWØ]
ˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆËŒÈŒŒ
ÈÝ\\ÈÈŒŒˆ™XÈVÂˆYÝZNŽ‘]™[Ž”Ú[\“[Ý™Y
ØÜ›ÛÜÚ[\ŠKˆYÝZNŽ‘]™[Ž“[Ý\ÙUÚY[Âˆ[š]ˆYÝZNŽ“[Ý\ÙUÚY[[š]Ž”Ú[ˆ[NˆYÝZNŽ™XÌŠŒLLŒ
Kˆ[ÙYšY\œÎˆYÝZNŽ“[ÙYšY\œÎŽ™Y˜][

KˆKˆKˆšY]ÜÜˆ
NÂˆBˆ]š\ÚX›WÜ™XÛÜ™Ù]Z[ÈHÛÛXÝÚXY\Ü×Ý^Ê	™^[™Y
Bˆš]\Š
Bˆ™š[\Š^^˜ÛÛZ[œÊ’Q”’QÑKURKT‘PÓÔ‘HŠJBˆ˜ÛÝ[

NÂˆ\ÜÙ\Jˆ
K‹LL
K˜ÛÛZ[œÊ	š\ÚX›WÜ™XÛÜ™Ù]Z[ÊKˆ˜HYÙHÛÛZ[œÈ][ÜÝ[ˆ™XÛÜ™È[™ÚÝ[™]™X[š\ÚX›H™XÛÜ™]Z[ÈY\ˆØÜ›Û[™ÎÈÛÝÝš\ÚX›WÜ™XÛÜ™Ù]Z[ßH‚ˆ
NÂˆB‚ˆÖÝ\ÝBˆ›ˆXY\Ü×ÝZWØØ[˜Ù[×Ù\ÚÝÜÜÜ[Ø]]ÛX][Û—Ø[™ÚÙY\×Üš[Ü—ØÚXÚÜÚ[

HÂˆ]›ÛÝBˆÝŽ™[ŽŽ[\Ù\Š
Kš›Ú[Š›Ü›X]J˜\˜Ú[›ÝX›ÛÚËXØ[˜Ù[]\Ý^ßH‹]ZYŽ›™]×Ý

JJNÂˆÝŽ™œÎŽ˜Ü™X]WÙ\Š	œ›ÛÝ
K™^XÝ
˜Ü™X]H\ÛÛ]YØ[˜Ù[][Ûˆš^\™H\™XÝÜžHŠNÂˆ]]X˜\ÙWÜ]H›ÛÝš›Ú[ŠœÛÝ\˜ÙKœÜ[]HŠNÂˆ]]X˜\ÙHH\Ü[]NŽÛÛ›™XÝ[ÛŽŽ›Ü[Š	™]X˜\ÙWÜ]
Bˆ™^XÝ
˜Ü™X]H\ÜÜØX›H™XY[Û›HÔSÛÝ\˜ÙHŠNÂˆ›Ü
]X˜\ÙJNÂˆ]ÛÝ\˜ÙWÚ\ÚØ™Y›Ü™HHÝŽ™œÎŽœ™XY
	™]X˜\ÙWÜ]
K™^XÝ
œ™XYÛÝ\˜ÙHž]\ÈŠNÂ‚ˆ]]]Ø\ÙNˆØ\ÙQš[HBˆÙ\™WÚœÛÛŽŽ™œ›ÛWÜÝŠ[˜ÛYWÜÝˆJ‹‹‹Ùš^\™\ËØÚ\ØÛÜœ™XÝ™\ÜË˜Ø\ÙKšœÛÛˆŠJBˆ™^XÝ
˜ÛÜœ™XÝ™\ÜÈš^\™H\ÈH˜[YØ\ÙHŠNÂˆ]XZÙWÚ›ØˆH˜[YNˆ	œÝ‹Ù\šY\Îˆ	œÝ‹]Y\žNˆ	œÝŸ]]ÛX][Û’›ØˆÂˆYˆ]ZYŽ›™]×Ý

KˆÚ\ÚYˆ›Û™Kˆ˜[YNˆ˜[YKš[Ê
Kˆ]X˜\ÙWÜ]ˆ]X˜\ÙWÜ]×ÜÝš[™×ÛÜÜÞJ
Kš[×ÛÝÛ™Y

KˆÙ\šY\ÎˆÙ\šY\Ëš[Ê
Kˆ]Y\žNˆ]Y\žKš[Ê
Kˆ\˜[Y]\œÎˆ™XÎŽ›™]Ê
Kˆ]Y\žWÝ[Y[Ý]ÛZ[]\ÎˆMKˆ[˜X›YˆYKˆZ[š[][WØÛÛ›™XÝ[ÛœÎˆKˆZ[š[][WØÛÛ™šY[˜ÙNˆ›Û™KˆX^[][WØÛÛ›™XÝ[ÛœÎˆ›Û™KˆX^[][WÜ™YÜ™\ÜÚ[ÛœÎˆ›Û™KˆX^[][WØYYØÛÛ›™XÝ[ÛœÎˆ›Û™KˆX^[][WØÛÛ›™XÝ[Û—Ü›Ü\WØÚ[™Ù\Îˆ›Û™KˆX^[][WÙ[]WÜ›Ü\WØÚ[™Ù\Îˆ›Û™KˆX^[][WÜÚÚ\YÜ›ÝÜÎˆÛÛYJ
Kˆ™\]Z\™WÝ[˜Ú[™ÙYÜØÚ[XNˆ˜[ÙKˆNÂˆ]ÝXØÙ\ÜÙ[Ú›ØˆHXZÙWÚ›ØŠˆ”Þ[]XÈÚXÚÜÚ[‹ˆ˜Ø[˜Ù[][Û‹XÚXÚÜÚ[‹ˆ”ÑSPÕ	ÔÞ[]XÈIÈTÈÛÝ\˜ÙK	ÔÞ[]XÈ‰ÈTÈ\™Ù]	ÕTÕS’ÉÈTÈ™[][ÛœÚ\‹ˆ
NÂˆ]Ø[˜Ù[X›WÚ›ØˆHXZÙWÚ›ØŠˆ”Þ[]XÈØ[˜Ù[X›H]Y\žH‹ˆ˜Ø[˜Ù[][Û‹XXÝ]™K\]Y\žH‹ˆ•ÒU‘PÕT”ÒU‘HÛÝ[\Š˜[YJHTÈ
ÑSPÕHS’SÓˆSÑSPÕ˜[YH
ÈH”“ÓHÛÝ[\ˆÒT‘H˜[YHL
HÑSPÕ	ÔÞ[]XÈÛÝ\˜ÙIÈTÈÛÝ\˜ÙK	ÔÞ[]XÈ\™Ù]	ÈTÈ\™Ù]	ÕTÕS’ÉÈTÈ™[][ÛœÚ\”“ÓHÛÝ[\ˆÒT‘H˜[YHH
ÑSPÕPV
˜[YJH”“ÓHÛÝ[\ŠH‹ˆ
NÂˆ]›Ø—ÚYÈH™XÈVÜÝXØÙ\ÜÙ[Ú›Ø‹šYØ[˜Ù[X›WÚ›Ø‹šYNÂˆØ\ÙK˜]]ÛX][Û—Ú›ØœÈH™XÈVÜÝXØÙ\ÜÙ[Ú›Ø‹Ø[˜Ù[X›WÚ›Ø—NÂ‚ˆ]Ø\ÙWÜ]H›ÛÝš›Ú[Š˜Ø[˜Ù[][Û‹˜Ø\ÙKšœÛÛˆŠNÂˆ]]]\H\Ž˜]]ÛX][Û—ØÛÛ^
Ø\ÙK	˜Ø\ÙWÜ]×ÜÝš[™×ÛÜÜÞJ
JNÂˆ]Ø]™YÚœÛÛˆH\ˆ˜Ý\œ™[ØØ\ÙWÚœÛÛŠ
Bˆ™^XÝ
œÙ\šX[^™HHØ[˜Ù[][ÛˆØ\ÙHŠNÂˆÝŽ™œÎŽÜš]J	˜Ø\ÙWÜ]	œØ]™YÚœÛÛŠK™^XÝ
œØ]™HHš^\™HØ\ÙH™Y›Ü™H]]ÛX][ÛˆŠNÂˆ\œØ]™YØØ\ÙWÙš[™Ù\œš[H\˜Ý\œ™[ØØ\ÙWÙš[™Ù\œš[

NÂˆ\™\Ú×ØØ\ÙWÚœÛÛˆHÛÛYJØ]™YÚœÛÛŠNÂˆ]ÛÛ^HYÝZNŽÛÛ^Ž™Y˜][

NÂˆ]]]œ˜[YHHYœ˜[YNŽ‘œ˜[YNŽ—Û™]×ÚÚ]\Ý

NÂˆ]]][YHHŒÂˆ\œÝ\Ø]]ÛX][Û—ÝÛÜšÊˆ›Ø—ÚYËˆ›Û™KˆYKˆ]]ÛX][Û”\˜[Y]\“Ý™\œšY\ÈÂˆÛØ˜[ˆ™XÎŽ›™]Ê
KˆØÛÜYˆ™XÎŽ›™]Ê
KˆKˆ›Û™Kˆ
NÂ‚ˆ]›ÙÜ™\ÜÈH\ˆ˜]]ÛX][Û—Ü›ÙÜ™\ÜÂˆ˜\×Ü™YŠ
Bˆ˜ÛÛ™Y

Bˆ™^XÝ
˜]]ÛX][ÛˆÛÜšÙ\ˆX›\Ú\È›ÙÜ™\ÜÈŠNÂˆ]Ý\YHÝŽ[YNŽ’[œÝ[Ž››ÝÊ
NÂˆÛÜÂˆ]Y\ÜØYÙHH›ÙÜ™\ÜË›ØÚÊ
K™^XÝ
œ™XY]]ÛX][Ûˆ›ÙÜ™\ÜÈŠK˜ÛÛ™J
NÂˆYˆY\ÜØYÙKœÝ\×ÝÚ]
”[›š[™È›ØˆˆÙˆˆŠHÂˆœ™XZÎÂˆBˆ\ÜÙ\JˆÝ\Y™[\ÙY

HÝŽ[YNŽ‘\˜][ÛŽŽ™œ›ÛWÜÙXÜÊL
KˆœÙXÛÛ™ÔS›ØˆY›ÝÝ\È\Ý›ÙÜ™\ÜÎˆÛY\ÜØYÙ_H‚ˆ
NÂˆÝŽ™XYŽœÛY\
ÝŽ[YNŽ‘\˜][ÛŽŽ™œ›ÛWÛZ[\ÊJJNÂˆBˆÝŽ™XYŽœÛY\
ÝŽ[YNŽ‘\˜][ÛŽŽ™œ›ÛWÛZ[\ÊL
JNÂˆ][›š[™×ÝZHBˆ™[™\—ÚXY\Ü×Ø\Ùœ˜[YJ	˜ÛÛ^	›]]\	›]]œ˜[YK[YK™XÎŽ›™]Ê
JNÂˆ\ÜÙ\Jš[™ÚXY\Ü×Ý^ÜÚ[
	œ[›š[™×ÝZK”ÔSÜ\˜][Ûˆ\È[›š[™ÈŠKš\×ÜÛÛYJ
JNÂˆ\ÜÙ\JˆÛÛXÝÚXY\Ü×Ý^Ê	œ[›š[™×ÝZJBˆš]\Š
Bˆ˜[žJ^^˜ÛÛZ[œÊ”[›š[™È›ØˆˆÙˆˆŠJBˆ
NÂˆ\ÜÙ\Jš[™ÚXY\Ü×Ý^ÜÚ[
	œ[›š[™×ÝZKØ[˜Ù[]]ÛX][ÛˆŠKš\×ÜÛÛYJ
JNÂˆ]ØY\—ØØ[˜Ù[HÛXÚ×ÚXY\Ü×Ýš\ÚX›WÝ^
ˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆ	›]][YKˆ	œ[›š[™×ÝZKˆØ[˜Ù[]]ÛX][Ûˆ‹ˆ
NÂˆ\ÜÙ\Jˆ\˜]]ÛX][Û—ØØ[˜Ù[ˆ›ØY
ÝŽœÞ[˜ÎŽ˜]ÛZXÎŽ“Ü™\š[™ÎŽXÜ]Z\™JBˆ
NÂˆ\ÜÙ\Ù\HJ\œÝ]\ËÐSÑSS‘ÈUUÓPUSÓˆŠNÂ‚ˆ]Ø[˜Ù[][Û—ÜÝ\YHÝŽ[YNŽ’[œÝ[Ž››ÝÊ
NÂˆÚ[H\˜]]ÛX][Û—ÝÛÜšÙ\‹š\×ÜÛÛYJ
HÂˆ\ÜÙ\JˆØ[˜Ù[][Û—ÜÝ\Y™[\ÙY

HÝŽ[YNŽ‘\˜][ÛŽŽ™œ›ÛWÜÙXÜÊMJKˆ˜Ø[˜Ù[YÔSÛÜšÙ\ˆÚÝ[š[š\Ú›Û\H‚ˆ
NÂˆÝŽ™XYŽœÛY\
ÝŽ[YNŽ‘\˜][ÛŽŽ™œ›ÛWÛZ[\ÊJJNÂˆ[YH
ÏHKŒÈŒŒÂˆ™[™\—ÚXY\Ü×Ø\Ùœ˜[YJ	˜ÛÛ^	›]]\	›]]œ˜[YK[YK™XÎŽ›™]Ê
JNÂˆBˆ]ÛÛ\]YØØ\ÙHH	˜\˜Ø\ÙNÂˆ]Ý]\ÈH	˜\œÝ]\ÎÂˆ\ÜÙ\JÝ]\Ë˜ÛÛZ[œÊUUÓPUSÓˆÐSÑSQŠKžÜÝ]\ßHŠNÂˆ\ÜÙ\Ù\HJÛÛ\]YØØ\ÙK˜]]ÛX][Û—Ü[œË›[Š
KŠNÂˆ\ÜÙ\JÛÛ\]YØØ\ÙK˜]]ÛX][Û—Ü[œÖÌKœÝXØÙ\ÜÊNÂˆ\ÜÙ\JXÛÛ\]YØØ\ÙK˜]]ÛX][Û—Ü[œÖÌWKœÝXØÙ\ÜÊNÂˆ\ÜÙ\JˆÛÛ\]YØØ\ÙK˜]]ÛX][Û—Ü[œÖÌWBˆ›Y\ÜØYÙBˆ×Ø\ØÚZWÛÝÙ\˜Ø\ÙJ
Bˆ˜ÛÛZ[œÊœÜ[]Y\žHØ[˜Ù[YžH[˜[\ÝŠBˆ
NÂˆ\ÜÙ\Ù\HJÛÛ\]YØØ\ÙKœÛ˜\ÚÝË›[Š
KJNÂˆ\ÜÙ\Ù\HJÛÛ\]YØØ\ÙKœÛ˜\ÚÝÖÌK˜ÛÛ›™XÝ[ÛœË›[Š
KJNÂˆ\ÜÙ\Ù\HJÛÛ\]YØØ\ÙK˜]]ÛX][Û—Ø˜]Ú\Ë›[Š
KJNÂˆ\ÜÙ\Ù\HJÛÛ\]YØØ\ÙK˜]]ÛX][Û—Ø˜]Ú\ÖÌK˜ÛÛ\]YÚ›ØœË›[Š
KJNÂˆ\ÜÙ\Ù\HJˆÛÛ\]YØØ\ÙK˜]]ÛX][Û—Ø˜]Ú\ÖÌK˜ÛÛ\]YÚ›ØœÖÌKš›Ø—ÚYˆÛÛ\]YØØ\ÙK˜]]ÛX][Û—Ü[œÖÌKš›Ø—ÚYˆ
NÂˆ]\œÚ\ÝYØØ\ÙNˆØ\ÙQš[HHÙ\™WÚœÛÛŽŽ™œ›ÛWÜÝŠˆ	œÝŽ™œÎŽœ™XYÝ×ÜÝš[™Ê	˜Ø\ÙWÜ]
K™^XÝ
˜Ø[˜Ù[YØ\ÙHÚXÚÜÚ[^\ÝÈŠKˆ
Bˆ™^XÝ
˜Ø[˜Ù[YØ\ÙHÚXÚÜÚ[\È˜[Y”ÓÓˆŠNÂˆ\ÜÙ\Ù\HJ\œÚ\ÝYØØ\ÙK˜]]ÛX][Û—Ü[œË›[Š
KŠNÂˆ\ÜÙ\Ù\HJˆÝŽ™œÎŽœ™XY
	™]X˜\ÙWÜ]
K™^XÝ
œ™XYÛÝ\˜ÙHY\ˆØ\\™HŠKˆÛÝ\˜ÙWÚ\ÚØ™Y›Ü™Bˆ
NÂˆÝŽ™œÎŽœ™[[Ý™WÙ\—Ø[
›ÛÝ
K™^XÝ
œ™[[Ý™HÛ›H\È\ÜÜØX›Hš^\™H\™XÝÜžHŠNÂˆB‚ˆÖÝ\ÝBˆ›ˆ[™\™XÝYØÛÛ›™XÝ[Û—ÚY[]WÚ\×Ù[™Ú[ÛÜ™\—Ú[™\[™[

HÂˆ]›ÜØ\™BˆØ[›ÛšXØ[ØÛÛ›™XÝ[ÛŠ’\˜›Üˆ‹“ÐÐUSÓˆ‹“X\˜H‹”T”ÓÓˆ‹•’TÒUQ‹˜[ÙJBˆ™^XÝ
˜[YÛÛ›™XÝ[ÛˆŠNÂˆ]™]™\œÙHBˆØ[›ÛšXØ[ØÛÛ›™XÝ[ÛŠ“X\˜H‹”T”ÓÓˆ‹’\˜›Üˆ‹“ÐÐUSÓˆ‹•’TÒUQ‹˜[ÙJBˆ™^XÝ
˜[YÛÛ›™XÝ[ÛˆŠNÂˆ\ÜÙ\Ù\HJ›ÜØ\™™]™\œÙJNÂˆB‚ˆÖÝ\ÝBˆ›ˆ\™XÝYØÛÛ›™XÝ[Û—ÚY[]WÜ™\Ù\™\×Ù[™Ú[ÛÜ™\Š
HÂˆ]›ÜØ\™HØ[›ÛšXØ[ØÛÛ›™XÝ[ÛŠ’\˜›Üˆ‹“ÐÐUSÓˆ‹“X\˜H‹”T”ÓÓˆ‹•’TÒUQ‹YJBˆ™^XÝ
˜[YÛÛ›™XÝ[ÛˆŠNÂˆ]™]™\œÙHHØ[›ÛšXØ[ØÛÛ›™XÝ[ÛŠ“X\˜H‹”T”ÓÓˆ‹’\˜›Üˆ‹“ÐÐUSÓˆ‹•’TÒUQ‹YJBˆ™^XÝ
˜[YÛÛ›™XÝ[ÛˆŠNÂˆ\ÜÙ\Û™HJ›ÜØ\™™]™\œÙK
NÂˆB‚ˆÖÝ\ÝBˆ›ˆ˜]\˜[ÚÙ^WÙ[[Z]\œ×ØØ[››ÝØÛÛYJ
HÂˆ]š\œÝHØ[›ÛšXØ[ØÛÛ›™XÝ[ÛŠ_ˆ‹”T”ÓÓˆ‹È‹”PÑH‹“S’È‹YJBˆ™^XÝ
˜[YÛÛ›™XÝ[ÛˆŠNÂˆ]ÙXÛÛ™HØ[›ÛšXØ[ØÛÛ›™XÝ[ÛŠH‹ŸT”ÓÓˆ‹È‹”PÑH‹“S’È‹YJBˆ™^XÝ
˜[YÛÛ›™XÝ[ÛˆŠNÂˆ\ÜÙ\Û™HJš\œÝÙXÛÛ™
NÂˆB‚ˆÖÝ\ÝBˆ›ˆYØXÞWÜÛ˜\ÚÝÚÙ^WÛX]Ú\×ÝWÛ™]×Û˜]\˜[ÚY[]J
HÂˆ]
ËËËË™]×ÚÙ^JHHØ[›ÛšXØ[ØÛÛ›™XÝ[ÛŠˆ“›ÜÝ\ˆ[\ÜÈ‹ˆ“Ô‘ÐS’VUSÓˆ‹ˆ”Y\ˆNHØ\™ZÝ\ÙH‹ˆ“ÐÐUSÓˆ‹ˆ“PTÑTÈ‹ˆ˜[ÙKˆ
Bˆ™^XÝ
˜[YÛÛ›™XÝ[ÛˆŠNÂˆ]˜XÝHÙ^NˆÝš[™ßÛÛ›™XÝ[Û‘˜XÝÂˆÙ^KˆÛÛ›™XÝ[Û—ÚYˆÝš[™ÎŽ›™]Ê
KˆÛÝ\˜ÙNˆ“›ÜÝ\ˆ[\ÜÈ‹š[Ê
KˆÛÝ\˜ÙWÝ\Nˆ“Ô‘ÐS’VUSÓˆ‹š[Ê
KˆÛÝ\˜ÙWÜ™\™\Ù[][ÛŽˆÝš[™ÎŽ›™]Ê
KˆÛÝ\˜ÙWÙ[]WÚYˆÝš[™ÎŽ›™]Ê
Kˆ\™Ù]ˆ”Y\ˆNHØ\™ZÝ\ÙH‹š[Ê
Kˆ\™Ù]Ý\Nˆ“ÐÐUSÓˆ‹š[Ê
Kˆ\™Ù]Ü™\™\Ù[][ÛŽˆÝš[™ÎŽ›™]Ê
Kˆ\™Ù]Ù[]WÚYˆÝš[™ÎŽ›™]Ê
KˆÛÝ\˜ÙWØ]šX]\Îˆ™XÎŽ›™]Ê
Kˆ\™Ù]Ø]šX]\Îˆ™XÎŽ›™]Ê
Kˆ]šX]\Îˆ™XÎŽ›™]Ê
Kˆ™[][ÛœÚ\ˆ“PTÑTÈ‹š[Ê
Kˆ]NˆŒŒKLKLŽ‹š[Ê
KˆÛÛ™šY[˜ÙNˆ‹ˆ\™XÝYˆ˜[ÙKˆÛÝ\˜ÙWÜ™Y™\™[˜ÙNˆ“ÐËNH‹š[Ê
Kˆ›Ý\ÎˆÝš[™ÎŽ›™]Ê
Kˆ™]šY]×ÙšY[Îˆ™XÎŽ›™]Ê
KˆNÂˆ]XZÙWÜÛ˜\ÚÝHÙ^NˆÝš[™ßÛÛ›™XÝ[Û”Û˜\ÚÝÂˆYˆÝ\\ŽŽ•]ZYŽ›™]×Ý

KˆÚ\ÚYˆ›Û™KˆÙ\šY\Îˆ\Ý‹š[Ê
KˆÛÝ\˜ÙWÚÙ^Nˆ™ŽŽ\Ý‹š[Ê
Kˆ]X˜\ÙWÜ]ˆ™ˆ‹š[Ê
KˆÛÛ™šYÝ\™YÙ]X˜\ÙWÜ]ˆ™ˆ‹š[Ê
Kˆ]Y\žNˆÝš[™ÎŽ›™]Ê
Kˆ\˜[Y]\œÎˆ™XÎŽ›™]Ê
KˆØ\\™YØ]ˆÝš[™ÎŽ›™]Ê
KˆÜ[]WÜØÚ[XWÝ™\œÚ[ÛŽˆ›Û™KˆÜ[]WÜØÚ[XWÙš[™Ù\œš[ˆ›Û™KˆÜ[]WÜØÚ[XWÛØš™XÝÎˆ›Û™KˆÛÛ›™XÝ[ÛœÎˆ™XÈVÙ˜XÝ
Ù^JWKˆÚÚ\YÜ›ÝÜÎˆˆNÂˆ]ÛHXZÙWÜÛ˜\ÚÝ
ˆ“›ÜÝ\ˆ[\ÜßÔ‘ÐS’VUSÓŸPTÑTßY\ˆNHØ\™ZÝ\Ù_ÐÐUSÓŸ˜[ÙHÌH‹š[Ê
Kˆ
NÂˆ]Ý\œ™[HXZÙWÜÛ˜\ÚÝ
›Ü›X]J›˜]\˜[]ŒŽžÛ™]×ÚÙ^_HŠJNÂˆ\ÜÙ\JÛÛ\\™WÜÛ˜\ÚÝÊ	›Û	˜Ý\œ™[
Kš\×Ù[\J
JNÂˆB‚ˆÖÝ\ÝBˆ›ˆ[]WÝ\WÛ^[Ý]ØÛ\Ý\œ×ÜÛÜYÛ˜[Y\×Ø[™Ü™\Ù\™\×Ü[œÊ
HÂˆ][]Y\ÈH™XÈVÂˆ^[Ý]Ù[]J–[H‹”T”ÓÓˆ‹˜[ÙJKˆ^[Ý]Ù[]J[H‹”T”ÓÓˆ‹˜[ÙJKˆ^[Ý]Ù[]J”[›™Y‹”T”ÓÓˆ‹YJKˆ^[Ý]Ù[]J’\˜›Üˆ‹“ÐÐUSÓˆ‹˜[ÙJKˆNÂˆ]ÜÚ][ÛœÈH[]WÝ\WÛ^[Ý]ÜÜÚ][ÛœÊ	™[]Y\ËKŠNÂˆ\ÜÙ\Ù\HJÜÚ][ÛœË›[Š
KÊNÂˆ\ÜÙ\J\ÜÚ][ÛœË˜ÛÛZ[œ×ÚÙ^J	™[]Y\ÖÌ—KšY
JNÂˆ][HHÜÚ][ÛœÖÉ™[]Y\ÖÌWKšYNÂˆ][HHÜÚ][ÛœÖÉ™[]Y\ÖÌKšYNÂˆ]\˜›ÜˆHÜÚ][ÛœÖÉ™[]Y\ÖÌ×KšYNÂˆ\ÜÙ\J[KŒˆ\˜›Ü‹Œ
NÂˆ\ÜÙ\J[KŒ[KŒ
NÂˆ\ÜÙ\Ù\HJ[KŒK[KŒJNÂˆB‚ˆÖÝ\ÝBˆ›ˆÛÛ[][š]WÛ^[Ý]Ü™\Ý[×Ø\™WÜ™Z™XÝYØY\—ØÚ\ÛÜ—ÙÜ˜\ÙY]Ê
HÂˆ]Ú\ÚYH]ZYŽ™œ›ÛWÝLLŽ
L
NÂˆ][]Y\ÈH™XÈVÂˆ^[Ý]Ù[]J‘š\œÝ‹”T”ÓÓˆ‹˜[ÙJKˆ^[Ý]Ù[]J”ÙXÛÛ™‹”T”ÓÓˆ‹YJKˆNÂˆ][šÜÈH™XÈVÜÝ\\ŽŽ“[šÈÂˆœ›ÛNˆ[]Y\ÖÌKšYˆÎˆ[]Y\ÖÌWKšYˆÛÛ›™XÝ[Û—ÚYˆ›[šËLH‹š[Ê
KˆX™[ˆTÔÓÐÒPUQÒU‹š[Ê
Kˆ]NˆÝš[™ÎŽ›™]Ê
KˆÛÛ™šY[˜ÙNˆ‹ˆ\™XÝYˆ˜[ÙKˆ›Ý\ÎˆÝš[™ÎŽ›™]Ê
KˆÛÝ\˜ÙWÛ›Ý\ÎˆÝš[™ÎŽ›™]Ê
KˆÛÝ\˜ÙWÜ™Y™\™[˜ÙNˆÝš[™ÎŽ›™]Ê
Kˆ[™Ù\ÝÜÛÝ\˜ÙNˆ›Û™Kˆ]šX]\Îˆ™XÎŽ›™]Ê
KˆWNÂˆ]™\Ý[HÝ\\ŽŽÛÛ[][š]S^[Ý]ÛÜšÙ\”™\Ý[ÂˆÚ\ÚYˆ[]WÚYÎˆ[]Y\Ëš]\Š
K›X\
[]_[]KšY
K˜ÛÛXÝ

KˆÜšYÚ[˜[ÜÜÚ][ÛœÎˆ[]Y\Âˆš]\Š
Bˆ›X\
[]_
[]Kž[]KžK[]KœÜÚ][Û—ÛØÚÙY
JBˆ˜ÛÛXÝ

Kˆ[š×Ù[™Ú[Îˆ[šÜËš]\Š
K›X\
[šß
[šË™œ›ÛK[šËÊJK˜ÛÛXÝ

KˆÜÚ][ÛœÎˆ™XÈVÊŒË
K
‹ÊWKˆNÂˆ\ÜÙ\JÝ\\ŽŽ˜ÛÛ[][š]WÛ^[Ý]ÜÛ˜\ÚÝÛX]Ú\ÊˆÚ\ÚY	™[]Y\Ë	›[šÜË	œ™\Ý[ˆ
JNÂˆ\ÜÙ\J\Ý\\ŽŽ˜ÛÛ[][š]WÛ^[Ý]ÜÛ˜\ÚÝÛX]Ú\Êˆ]ZYŽ™œ›ÛWÝLLŽ
LJKˆ	™[]Y\Ëˆ	›[šÜËˆ	œ™\Ý[ˆ
JNÂ‚ˆ]]][Ý™YÙ[]Y\ÈH[]Y\Ë˜ÛÛ™J
NÂˆ[Ý™YÙ[]Y\ÖÌKž
ÏHŒNÂˆ\ÜÙ\J\Ý\\ŽŽ˜ÛÛ[][š]WÛ^[Ý]ÜÛ˜\ÚÝÛX]Ú\ÊˆÚ\ÚYˆ	›[Ý™YÙ[]Y\Ëˆ	›[šÜËˆ	œ™\Ý[ˆ
JNÂ‚ˆ]Ú[™ÙYÛ[šÜÈH™XÈVÜÝ\\ŽŽ“[šÈÂˆœ›ÛNˆ[]Y\ÖÌWKšYˆ‹›[šÜÖÌK˜ÛÛ™J
BˆWNÂˆ\ÜÙ\J\Ý\\ŽŽ˜ÛÛ[][š]WÛ^[Ý]ÜÛ˜\ÚÝÛX]Ú\ÊˆÚ\ÚYˆ	™[]Y\Ëˆ	˜Ú[™ÙYÛ[šÜËˆ	œ™\Ý[ˆ
JNÂ‚ˆ]™\ÝÜ™HHÝ\\ŽŽÛÛ[][š]S^[Ý]™\ÝÜ™TÛ˜\ÚÝÂˆÚ\ÚYˆ[]Y\Îˆ[]Y\Âˆš]\Š
Bˆ›X\
[]_
[]KšY[]Kž[]KžK[]KœÜÚ][Û—ÛØÚÙY
JBˆ˜ÛÛXÝ

KˆNÂˆ\ÜÙ\JÝ\\ŽŽ˜ÛÛ[][š]WÛ^[Ý]Ü™\ÝÜ™WÛX]Ú\ÊˆÚ\ÚY	™[]Y\Ë	œ™\ÝÜ™Bˆ
JNÂˆ\ÜÙ\J\Ý\\ŽŽ˜ÛÛ[][š]WÛ^[Ý]Ü™\ÝÜ™WÛX]Ú\Êˆ]ZYŽ™œ›ÛWÝLLŽ
LJKˆ	™[]Y\Ëˆ	œ™\ÝÜ™Bˆ
JNÂˆ]]]Ú[™ÙYÜ[ˆH[]Y\Ë˜ÛÛ™J
NÂˆÚ[™ÙYÜ[–ÌWKœÜÚ][Û—ÛØÚÙYH˜[ÙNÂˆ\ÜÙ\J\Ý\\ŽŽ˜ÛÛ[][š]WÛ^[Ý]Ü™\ÝÜ™WÛX]Ú\ÊˆÚ\ÚYˆ	˜Ú[™ÙYÜ[‹ˆ	œ™\ÝÜ™Bˆ
JNÂˆB‚ˆÖÝ\ÝBˆ›ˆXY\Ü×ÝšY]×ÛY[WØ\œ˜[™Ù\×Ø[™Ü™\ÝÜ™\×ØÛÛ[][š]WÙ›Ü˜ÙWÛ^[Ý]

HÂˆ]]]Ø\ÙNˆØ\ÙQš[HBˆÙ\™WÚœÛÛŽŽ™œ›ÛWÜÝŠ[˜ÛYWÜÝˆJ‹‹‹Ùš^\™\ËØÚ\ØÛÜœ™XÝ™\ÜË˜Ø\ÙKšœÛÛˆŠJBˆ™^XÝ
˜ÚXÚÙYZ[ˆÚ\š^\™H\È˜[YŠNÂˆ]]][]Y\ÈH™XÈVÂˆ^[Ý]Ù[]J“›Ü‹”T”ÓÓˆ‹˜[ÙJKˆ^[Ý]Ù[]J”[›™Y‹”T”ÓÓˆ‹YJKˆ^[Ý]Ù[]J”ÛÝ]‹”T”ÓÓˆ‹˜[ÙJKˆNÂˆ›Üˆ
[™^[]JH[ˆ[]Y\Ëš]\—Û]]

K™[[Y\˜]J
HÂˆ[]KšYH]ZYŽ™œ›ÛWÝLLŽ
[™^\ÈLLŽ
ÈJNÂˆBˆ[]Y\ÖÌKžHŒLŽÂˆ[]Y\ÖÌKžHHŒNÂˆ[]Y\ÖÌWKžHŒÌNÂˆ[]Y\ÖÌWKžHHÎÂˆ[]Y\ÖÌ—KžHŽÂˆ[]Y\ÖÌ—KžHHÎÂˆØ\ÙK™[]Y\ÈH[]Y\ÎÂˆ]YÎˆ™XÏÏˆHØ\ÙK™[]Y\Ëš]\Š
K›X\
[]_[]KšY
K˜ÛÛXÝ

NÂˆØ\ÙK›[šÜÈHÊYÖÌKYÖÌWJK
YÖÌWKYÖÌ—JK
YÖÌKYÖÌ—JWBˆš[×Ú]\Š
Bˆ›X\

œ›ÛKÊ_Ý\\ŽŽ“[šÈÂˆœ›ÛKˆËˆÛÛ›™XÝ[Û—ÚYˆ›Ü›X]JšXY\ÜË[^[Ý]^Ùœ›Û_K^ÝßHŠKˆX™[ˆÓÓ•PÕÈ‹š[Ê
Kˆ]NˆÝš[™ÎŽ›™]Ê
KˆÛÛ™šY[˜ÙNˆ‹ˆ\™XÝYˆ˜[ÙKˆ›Ý\ÎˆÝš[™ÎŽ›™]Ê
KˆÛÝ\˜ÙWÛ›Ý\ÎˆÝš[™ÎŽ›™]Ê
KˆÛÝ\˜ÙWÜ™Y™\™[˜ÙNˆÝš[™ÎŽ›™]Ê
Kˆ[™Ù\ÝÜÛÝ\˜ÙNˆ›Û™Kˆ]šX]\Îˆ™XÎŽ›™]Ê
KˆJBˆ˜ÛÛXÝ

NÂˆ]ÜšYÚ[˜[ˆ™XÏÏˆHØ\ÙBˆ™[]Y\Âˆš]\Š
Bˆ›X\
[]_
[]Kž[]KžK[]KœÜÚ][Û—ÛØÚÙY
JBˆ˜ÛÛXÝ

NÂˆ]]]\H\Ž˜]]ÛX][Û—ØÛÛ^
Ø\ÙK‹Ý\ÚXY\ÜËXÛÛ[][š]K[^[Ý]˜Ø\ÙKšœÛÛˆŠNÂˆ\›^[Ý]Û[ÙHHÝ\\ŽŽ“^[Ý][ÙNŽÛÛ[][š]Q›Ü˜ÙNÂˆ]ÛÛ^HYÝZNŽÛÛ^Ž™Y˜][

NÂˆ]]]œ˜[YHHYœ˜[YNŽ‘œ˜[YNŽ—Û™]×ÚÚ]\Ý

NÂˆ]]][YHHŒÂ‚ˆ][š]X[H™[™\—ÚXY\Ü×Ø\Ùœ˜[YJ	˜ÛÛ^	›]]\	›]]œ˜[YK[YK™XÎŽ›™]Ê
JNÂˆ\ÜÙ\Jš[™ÚXY\Ü×Ý^ÜÚ[
	š[š]X[•šY]ø )ˆŠKš\×ÜÛÛYJ
JNÂˆÛXÚ×ÚXY\Ü×Ý^
	˜ÛÛ^	›]]\	›]]œ˜[YK	›]][YK•šY]ø )ˆŠNÂˆ]\œ˜[™ÙWÛY[HBˆ™[™\—ÚXY\Ü×Ø\Ùœ˜[YJ	˜ÛÛ^	›]]\	›]]œ˜[YK[YK™XÎŽ›™]Ê
JNÂˆ\ÜÙ\Jš[™ÚXY\Ü×Ý^ÜÚ[
	˜\œ˜[™ÙWÛY[K\œ˜[™ÙHÚ\ŠKš\×ÜÛÛYJ
JNÂˆÛXÚ×ÚXY\Ü×Ýš\ÚX›WÝ^
ˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆ	›]][YKˆ	˜\œ˜[™ÙWÛY[Kˆ\œ˜[™ÙHÚ\‹ˆ
NÂ‚ˆ›ÜˆÈ[ˆ‹ŒLÂˆYˆ\›^[Ý]ÝÛÜšÙ\‹š\×Û›Û™J
H	‰ˆ\›^[Ý]Ü™\ÝÜ™Kš\×ÜÛÛYJ
HÂˆœ™XZÎÂˆBˆÝŽ™XYŽœÛY\
ÝŽ[YNŽ‘\˜][ÛŽŽ™œ›ÛWÛZ[\ÊJJNÂˆ[YH
ÏHKŒÈŒŒÂˆ™[™\—ÚXY\Ü×Ø\Ùœ˜[YJ	˜ÛÛ^	›]]\	›]]œ˜[YK[YK™XÎŽ›™]Ê
JNÂˆBˆ\ÜÙ\J\›^[Ý]ÝÛÜšÙ\‹š\×Û›Û™J
K›^[Ý]ÛÜšÙ\ˆÚÝ[š[š\ÚŠNÂˆ]Û˜\ÚÝH\ˆ›^[Ý]Ü™\ÝÜ™Bˆ˜\×Ü™YŠ
Bˆ™^XÝ
\œ˜[™ÙHÚ\ÝÜ™\ÈH™\ÝÜ™HÛ˜\ÚÝŠNÂˆ\ÜÙ\JÝ\\ŽŽ˜ÛÛ[][š]WÛ^[Ý]Ü™\ÝÜ™WÛX]Ú\Êˆ\˜Ø\ÙK˜XÝ]™WØÚ\ÚYˆ	˜\˜Ø\ÙK™[]Y\ËˆÛ˜\ÚÝˆ
JNÂˆ\ÜÙ\Ù\HJˆ
\˜Ø\ÙK™[]Y\ÖÌWKž\˜Ø\ÙK™[]Y\ÖÌWKžJKˆ
ÜšYÚ[˜[ÌWKŒÜšYÚ[˜[ÌWKŒJKˆœ[›™Y›ÙH™[XZ[œÈ[ˆXÙH\š[™È\œ˜[™Ù[Y[‹ˆ
NÂˆ\ÜÙ\Û™HJˆ
\˜Ø\ÙK™[]Y\ÖÌKž\˜Ø\ÙK™[]Y\ÖÌKžJKˆ
ÜšYÚ[˜[ÌKŒÜšYÚ[˜[ÌKŒJKˆ˜\œ˜[™Ù[Y[Ú[™Ù\ÈH[Ý˜X›H›ÙH‹ˆ
NÂ‚ˆÛXÚ×ÚXY\Ü×Ý^
	˜ÛÛ^	›]]\	›]]œ˜[YK	›]][YK•šY]ø )ˆŠNÂˆ]™\ÝÜ™WÛY[HBˆ™[™\—ÚXY\Ü×Ø\Ùœ˜[YJ	˜ÛÛ^	›]]\	›]]œ˜[YK[YK™XÎŽ›™]Ê
JNÂˆ\ÜÙ\Jˆš[™ÚXY\Ü×Ý^ÜÚ[
	œ™\ÝÜ™WÛY[K”™\ÝÜ™HÜÚ][ÛœÈœ›ÛH™Y›Ü™H›Ü˜ÙH^[Ý]ŠBˆš\×ÜÛÛYJ
Bˆ
NÂˆÛXÚ×ÚXY\Ü×Ýš\ÚX›WÝ^
ˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆ	›]][YKˆ	œ™\ÝÜ™WÛY[Kˆ”™\ÝÜ™HÜÚ][ÛœÈœ›ÛH™Y›Ü™H›Ü˜ÙH^[Ý]‹ˆ
NÂˆ›Üˆ
[]K
K[›™Y
JH[ˆ\˜Ø\ÙK™[]Y\Ëš]\Š
Kžš\
ÜšYÚ[˜[
HÂˆ\ÜÙ\Ù\HJ
[]Kž[]KžK[]KœÜÚ][Û—ÛØÚÙY
K
K[›™Y
JNÂˆBˆ\ÜÙ\J\›^[Ý]Ü™\ÝÜ™Kš\×Û›Û™J
JNÂˆB‚ˆÖÝ\ÝBˆ›ˆÚ\ÝÜÛÙÞWÙœ˜[YWÙ›ÛÝÜ×ÜÝÚ]ÚÙ\XØ]WØ[™Û™]×ØÚ\ÛY™XÞXÛJ
HÂˆ]]]Ø\ÙNˆØ\ÙQš[HBˆÙ\™WÚœÛÛŽŽ™œ›ÛWÜÝŠ[˜ÛYWÜÝˆJ‹‹‹Ùš^\™\ËØÚ\ØÛÜœ™XÝ™\ÜË˜Ø\ÙKšœÛÛˆŠJBˆ™^XÝ
˜ÚXÚÙYZ[ˆÚ\š^\™H\È˜[YŠNÂˆ]ÜšYÚ[˜[ÚYHØ\ÙK˜XÝ]™WØÚ\ÚYÂˆ]ÜšYÚ[˜[Ø›Ý[™ÈHËLŒLL‹ŒŒÍ‹ŒNÂˆ][\›˜]WÚYH]ZYŽ›™]×Ý

NÂˆ][\›˜]WØ›Ý[™ÈHÌLŒŒŒÌŒŒNÂˆØ\ÙK˜Ú\ØÛÛÜ™[˜]WØ›Ý[™ÈHÛÛYJÜšYÚ[˜[Ø›Ý[™ÊNÂˆØ\ÙK˜Ú\ÝXœËœ\Ú
Ú\ØÝ[Y[ÂˆYˆ[\›˜]WÚYˆ]Nˆ[\›˜]HÜÛÙÞH‹š[Ê
Kˆ›ÛÛNˆKŒˆ[ŽˆÌŒŒKˆÛÛÜ™[˜]WØ›Ý[™ÎˆÛÛYJ[\›˜]WØ›Ý[™ÊKˆ[]Y\Îˆ™XÈVÛ^[Ý]Ù[]J[\›˜]H‹”T”ÓÓˆ‹˜[ÙJWKˆ[šÜÎˆ™XÎŽ›™]Ê
KˆX™[Îˆ™XÎŽ›™]Ê
Kˆ[\]WÚYˆ›Û™KˆJNÂ‚ˆ]]]\H\Ž˜]]ÛX][Û—ØÛÛ^
Ø\ÙK‹Ý\ÝÜÛÙÞK[Y™XÞXÛK˜Ø\ÙKšœÛÛˆŠNÂˆ\œÝÚ]ÚØÚ\
[\›˜]WÚY
NÂˆ\ÜÙ\Ù\HJ\˜Ø\ÙK˜Ú\ØÛÛÜ™[˜]WØ›Ý[™ËÛÛYJ[\›˜]WØ›Ý[™ÊJNÂˆ\ÜÙ\Ù\HJˆ\˜Ø\ÙBˆ˜Ú\ÝXœÂˆš]\Š
Bˆ™š[™
Ú\Ú\šYOHÜšYÚ[˜[ÚY
Bˆ˜[™Ý[ŠÚ\Ú\˜ÛÛÜ™[˜]WØ›Ý[™ÊKˆÛÛYJÜšYÚ[˜[Ø›Ý[™ÊKˆœÝÚ]Ú[™ÈØ]™\ÈHÝ]ÛÚ[™ÈÚ\	ÜÈÜÛÙÞHœ˜[YH‹ˆ
NÂ‚ˆ\œÝÚ]ÚØÚ\
ÜšYÚ[˜[ÚY
NÂˆ\ÜÙ\Ù\HJ\˜Ø\ÙK˜Ú\ØÛÛÜ™[˜]WØ›Ý[™ËÛÛYJÜšYÚ[˜[Ø›Ý[™ÊJNÂˆ\™\XØ]WØXÝ]™WØÚ\

NÂˆ\ÜÙ\Ù\HJ\˜Ø\ÙK˜Ú\ØÛÛÜ™[˜]WØ›Ý[™ËÛÛYJÜšYÚ[˜[Ø›Ý[™ÊJNÂˆ]\XØ]WÚYH\˜Ø\ÙK˜XÝ]™WØÚ\ÚYÂˆ\œÝÚ]ÚØÚ\
ÜšYÚ[˜[ÚY
NÂˆ\ÜÙ\Ù\HJ\˜Ø\ÙK˜Ú\ØÛÛÜ™[˜]WØ›Ý[™ËÛÛYJÜšYÚ[˜[Ø›Ý[™ÊJNÂˆ\œÝÚ]ÚØÚ\
\XØ]WÚY
NÂˆ\ÜÙ\Ù\HJ\˜Ø\ÙK˜Ú\ØÛÛÜ™[˜]WØ›Ý[™ËÛÛYJÜšYÚ[˜[Ø›Ý[™ÊJNÂ‚ˆ\˜Ü™X]WØÚ\
˜[ÙJNÂˆ\ÜÙ\Ù\HJ\˜Ø\ÙK˜Ú\ØÛÛÜ™[˜]WØ›Ý[™Ë›Û™JNÂˆ\ÜÙ\Ù\HJˆ\˜Ø\ÙBˆ˜Ú\ÝXœÂˆš]\Š
Bˆ™š[™
Ú\Ú\šYOH\XØ]WÚY
Bˆ˜[™Ý[ŠÚ\Ú\˜ÛÛÜ™[˜]WØ›Ý[™ÊKˆÛÛYJÜšYÚ[˜[Ø›Ý[™ÊKˆ˜Ü™X][™ÈH›[šÈÚ\™\Ù\™\ÈH\XØ]IÜÈØ]™Yœ˜[YH‹ˆ
NÂˆB‚ˆÖÝ\ÝBˆ›ˆ\™ÙWØÚ\ÝX—ÜÝš\ÚÙY\×Û\ÝØÚ\Ü™XXÚX›WØ]ÛZ[š[][WÝÚ[™ÝÊ
HÂˆ]]]Ø\ÙNˆØ\ÙQš[HBˆÙ\™WÚœÛÛŽŽ™œ›ÛWÜÝŠ[˜ÛYWÜÝˆJ‹‹‹Ùš^\™\ËØÚ\ØÛÜœ™XÝ™\ÜË˜Ø\ÙKšœÛÛˆŠJBˆ™^XÝ
˜ÚXÚÙYZ[ˆÚ\š^\™H\È˜[YŠNÂˆØ\ÙK˜Ú\ÝXœÈH
‹L
Bˆ›X\
[™^Ú\ØÝ[Y[ÂˆYˆ]ZYŽ™œ›ÛWÝLLŽ
ŒÌ
È[™^\ÈLLŽ
Kˆ]Nˆ›Ü›X]J”Ø]™YÚ\PHÚ[™^ŒßHŠKˆ›ÛÛNˆÝ\\ŽŽ™Y˜][ØÚ\Þ›ÛÛJ
Kˆ[ŽˆÌŒŒKˆÛÛÜ™[˜]WØ›Ý[™Îˆ›Û™Kˆ[]Y\Îˆ™XÎŽ›™]Ê
Kˆ[šÜÎˆ™XÎŽ›™]Ê
KˆX™[Îˆ™XÎŽ›™]Ê
Kˆ[\]WÚYˆ›Û™KˆJBˆ˜ÛÛXÝ

NÂˆ]]]\H\Ž˜]]ÛX][Û—ØÛÛ^
Ø\ÙK‹Ý\ØÚ\]XœËML˜Ø\ÙKšœÛÛˆŠNÂˆ]ÛÛ^HYÝZNŽÛÛ^Ž™Y˜][

NÂˆ]]]œ˜[YHHYœ˜[YNŽ‘œ˜[YNŽ—Û™]×ÚÚ]\Ý

NÂˆ]šY]ÜÜHYÝZNŽ™XÌŠLŒLŒ
NÂˆ]Ú\\ÈBˆ™[™\—ÚXY\Ü×Ø\Ùœ˜[YWØ]
	˜ÛÛ^	›]]\	›]]œ˜[YKŒ™XÎŽ›™]Ê
KšY]ÜÜ
NÂˆ]ØÜ™Y[ˆHYÝZNŽ”™XÝŽ™œ›ÛWÛZ[—ÜÚ^™JYÝZNŽ”ÜÌŽŽ–‘T“ËšY]ÜÜ
NÂˆ›ÜˆXÝ[Ûˆ[ˆÂˆ»ï"È™]ÈÚ\‹ˆ‘\XØ]HÚ\‹ˆÛÜHÙ[XÝ[ÛˆÈ™]ÈÚ\‹ˆHÂˆ]Ú[Hš[™ÚXY\Ü×Ý^ÜÚ[
	œÚ\\ËXÝ[ÛŠBˆ[Ü˜\ÛÜ—Ù[ÙJ[šXÈJ˜Ú\XÝ[ÛˆØXÝ[ÛŽßH]\Ý™H™[™\™YŠJNÂˆ\ÜÙ\JˆØÜ™Y[‹˜ÛÛZ[œÊÚ[
Kˆ˜Ú\XÝ[ÛˆØXÝ[ÛŽßH]ÜÚ[ßH]\ÝÝ^Hš\ÚX›H[ˆÝšY]ÜÜßH‚ˆ
NÂˆBˆ]š\œÝÝXˆHš[™ÚXY\Ü×Ý^ÜÚ[
	œÚ\\Ë”Ø]™YÚ\PHŠBˆ™^XÝ
™š\œÝØ]™YÚ\Xˆ\Èš\ÚX›H™Y›Ü™HØÜ›Û[™ÈŠNÂˆ]]][YHHŒÂˆ[YH
ÏHKŒÈŒŒÂˆ™[™\—ÚXY\Ü×Ø\Ùœ˜[YWØ]
ˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆ[YKˆ™XÈVÙYÝZNŽ‘]™[Ž”Ú[\“[Ý™Y
š\œÝÝXŠWKˆšY]ÜÜˆ
NÂˆ[YH
ÏHKŒÈŒŒÂˆ™[™\—ÚXY\Ü×Ø\Ùœ˜[YWØ]
ˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆ[YKˆ™XÈVÙYÝZNŽ‘]™[Ž”Ú[\]ÛˆÂˆÜÎˆš\œÝÝX‹ˆ]ÛŽˆYÝZNŽ”Ú[\]ÛŽŽ”š[X\žKˆ™\ÜÙYˆYKˆ[ÙYšY\œÎˆYÝZNŽ“[ÙYšY\œÎŽ™Y˜][

KˆWKˆšY]ÜÜˆ
NÂˆ[YH
ÏHKŒÈŒŒÂˆ™[™\—ÚXY\Ü×Ø\Ùœ˜[YWØ]
ˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆ[YKˆ™XÈVÙYÝZNŽ‘]™[Ž”Ú[\]ÛˆÂˆÜÎˆš\œÝÝX‹ˆ]ÛŽˆYÝZNŽ”Ú[\]ÛŽŽ”š[X\žKˆ™\ÜÙYˆ˜[ÙKˆ[ÙYšY\œÎˆYÝZNŽ“[ÙYšY\œÎŽ™Y˜][

KˆWKˆšY]ÜÜˆ
NÂˆ]š\œÝØÛXÚÙYHÛÛ^š[\˜XÝ[Û—ÜÛ˜\ÚÝ
Û˜\ÚÝÛ˜\ÚÝ˜ÛXÚÙY
NÂˆ\ÜÙ\Ù\HJ\˜Ø\ÙK˜XÝ]™WØÚ\Ý]K”Ø]™YÚ\PHŠNÂˆ]]]ØÜ›ÛYÜÚ\\ÈHÚ\\ÎÂˆ›ÜˆÈ[ˆ‹ŽÂˆ[YH
ÏHKŒÈŒŒÂˆØÜ›ÛYÜÚ\\ÈH™[™\—ÚXY\Ü×Ø\Ùœ˜[YWØ]
ˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆ[YKˆ™XÈVÂˆYÝZNŽ‘]™[Ž”Ú[\“[Ý™Y
š\œÝÝXŠKˆYÝZNŽ‘]™[Ž“[Ý\ÙUÚY[Âˆ[š]ˆYÝZNŽ“[Ý\ÙUÚY[[š]Ž”Ú[ˆ[NˆYÝZNŽ™XÌŠLWÌŒŒ
Kˆ[ÙYšY\œÎˆYÝZNŽ“[ÙYšY\œÎŽ™Y˜][

KˆKˆKˆšY]ÜÜˆ
NÂˆYˆš[™ÚXY\Ü×Ý^ÜÚ[
	œØÜ›ÛYÜÚ\\Ë”Ø]™YÚ\PHNHŠBˆš\×ÜÛÛYWØ[™
Ú[ØÜ™Y[‹˜ÛÛZ[œÊÚ[
JBˆÂˆœ™XZÎÂˆBˆBˆ›ÜˆÈ[ˆ‹HÂˆ[YH
ÏHKŒÈŒŒÂˆØÜ›ÛYÜÚ\\ÈH™[™\—ÚXY\Ü×Ø\Ùœ˜[YWØ]
ˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆ[YKˆ™XÎŽ›™]Ê
KˆšY]ÜÜˆ
NÂˆBˆ]\ÝÝXˆHš[™ÚXY\Ü×Ý^ÜÚ[
	œØÜ›ÛYÜÚ\\Ë”Ø]™YÚ\PHNHŠBˆ™^XÝ
›\ÝØ]™YÚ\Xˆ\È™[™\™YY\ˆØÜ›Û[™ÈŠNÂˆ\ÜÙ\JˆØÜ™Y[‹˜ÛÛZ[œÊ\ÝÝXŠKˆ›\ÝÚ\Xˆ]Û\ÝÝXŽßH\ÈÝ]ÚYHHÝšY]ÜÜßHšY]ÜÜ‚ˆ
NÂˆ[YH
ÏHKŒÈŒŒÂˆ™[™\—ÚXY\Ü×Ø\Ùœ˜[YWØ]
ˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆ[YKˆ™XÈVÙYÝZNŽ‘]™[Ž”Ú[\“[Ý™Y
\ÝÝXŠWKˆšY]ÜÜˆ
NÂˆ]\ÝÚÝ™\™YHÛÛ^š[\˜XÝ[Û—ÜÛ˜\ÚÝ
Û˜\ÚÝÛ˜\ÚÝšÝ™\™Y˜ÛÛ™J
JNÂˆ[YH
ÏHKŒÈŒŒÂˆ™[™\—ÚXY\Ü×Ø\Ùœ˜[YWØ]
ˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆ[YKˆ™XÈVÙYÝZNŽ‘]™[Ž”Ú[\]ÛˆÂˆÜÎˆ\ÝÝX‹ˆ]ÛŽˆYÝZNŽ”Ú[\]ÛŽŽ”š[X\žKˆ™\ÜÙYˆYKˆ[ÙYšY\œÎˆYÝZNŽ“[ÙYšY\œÎŽ™Y˜][

KˆWKˆšY]ÜÜˆ
NÂˆ[YH
ÏHKŒÈŒŒÂˆ]š[˜[ÜÚ\\ÈH™[™\—ÚXY\Ü×Ø\Ùœ˜[YWØ]
ˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆ[YKˆ™XÈVÙYÝZNŽ‘]™[Ž”Ú[\]ÛˆÂˆÜÎˆ\ÝÝX‹ˆ]ÛŽˆYÝZNŽ”Ú[\]ÛŽŽ”š[X\žKˆ™\ÜÙYˆ˜[ÙKˆ[ÙYšY\œÎˆYÝZNŽ“[ÙYšY\œÎŽ™Y˜][

KˆWKˆšY]ÜÜˆ
NÂˆ]\ÝØÛXÚÙYHÛÛ^š[\˜XÝ[Û—ÜÛ˜\ÚÝ
Û˜\ÚÝÛ˜\ÚÝ˜ÛXÚÙY
NÂˆ]ÛXÚÙYÜ™\ÜÛœÙHH\ÝØÛXÚÙY˜[™Ý[ŠYÛÛ^œ™XYÜ™\ÜÛœÙJY
JNÂˆ\ÜÙ\Ù\HJˆ\˜Ø\ÙK˜XÝ]™WØÚ\Ý]K”Ø]™YÚ\PHNH‹ˆ˜ÛXÚÈ]Û\ÝÝXŽßHY›ÝÙ[XÝH\ÝXŽÈÝ]\ÎˆßNÈš\œÝÛXÚÙYÚYÙ]ˆÙš\œÝØÛXÚÙYßNÈÝ™\™YÚYÙ]ÎˆÛ\ÝÚÝ™\™YßNÈÛXÚÙYÚYÙ]ˆÛ\ÝØÛXÚÙYßH™\ÜÛœÙNˆØÛXÚÙYÜ™\ÜÛœÙNßH‹ˆ\œÝ]\Ëˆ
NÂˆ]XÝ]™WÝXˆHš[™ÚXY\Ü×Ý^ÜÚ[
	™š[˜[ÜÚ\\Ë”Ø]™YÚ\PHNHŠBˆ™^XÝ
˜XÝ]™HÚ\]H™[XZ[œÈ[ˆHXˆÝš\Y\ˆÝÚ]Ú[™ÈŠNÂˆ]XÝ]™WÝX—Ú\×Ýš\ÚX›HHš[˜[ÜÚ\\Ëš]\Š
K˜[žJÛ\YÂˆš[™ÚXY\Ü×Ý^ÜÚ[
ÝŽœÛXÙNŽ™œ›ÛWÜ™YŠÛ\Y
K”Ø]™YÚ\PHNHŠBˆš\×ÜÛÛYWØ[™
Ú[Û\Y˜Û\Ü™XÝ˜ÛÛZ[œÊÚ[
JBˆJNÂˆ\ÜÙ\JˆXÝ]™WÝX—Ú\×Ýš\ÚX›Kˆ˜XÝ]™HÚ\Xˆ]ØXÝ]™WÝXŽßH]\Ý™[XZ[ˆÚ][ˆHX‹\Ýš\Û\Y\ˆÝÚ]Ú[™È‚ˆ
NÂˆB‚ˆÖÝ\ÝBˆ›ˆ[]WÝ\WÛ^[Ý]ØY\×ØÛ\Ý\—ÙÜšYÝ×ØØ[˜\×Ø\ÜXÝ

HÂˆ][]Y\ÈH
‹ŠBˆ›X\
[™^^[Ý]Ù[]J	™›Ü›X]J‘[]HÚ[™^HŠK	™›Ü›X]J•TK^Ú[™^HŠK˜[ÙJJBˆ˜ÛÛXÝŽ™XÏÏŠ
NÂˆ]˜\œ›ÝÈH[]WÝ\WÛ^[Ý]ÜÜÚ][ÛœÊ	™[]Y\ËÍJNÂˆ]ÚYHH[]WÝ\WÛ^[Ý]ÜÜÚ][ÛœÊ	™[]Y\Ë‹JNÂˆ]\Ý[˜ÝØÛÛ[[œÈHÜÚ][ÛœÎˆ	œÝŽ˜ÛÛXÝ[ÛœÎŽ’\ÚX\]ZY
ŒÌ‹ŒÌŠOŸÂˆ]]]ÛÛ[[œÈHÜÚ][ÛœÂˆ˜[Y\Ê
Bˆ›X\

Ê_

ˆLÌŒ
Kœ›Ý[™

H\ÈLÌŠBˆ˜ÛÛXÝŽ™XÏÏŠ
NÂˆÛÛ[[œËœÛÜÝ[œÝX›J
NÂˆÛÛ[[œË™Y\

NÂˆÛÛ[[œË›[Š
BˆNÂˆ\ÜÙ\Ù\HJ\Ý[˜ÝØÛÛ[[œÊ	›˜\œ›ÝÊKÊNÂˆ\ÜÙ\Ù\HJ\Ý[˜ÝØÛÛ[[œÊ	ÚYJK
NÂˆ\ÜÙ\JÚYVÉ™[]Y\ÖÌKšYKŒHÚYVÉ™[]Y\ÖÍKšYKŒJNÂˆB‚ˆÖÝ\ÝBˆ›ˆ[]WÝ\WÛ^[Ý]ØÙ[\œ×ØWÜ\X[ØÛ\Ý\—Ü›ÝÊ
HÂˆ][]Y\ÈH
‹
Bˆ›X\
[™^^[Ý]Ù[]J	™›Ü›X]J‘[]HÚ[™^HŠK”T”ÓÓˆ‹˜[ÙJJBˆ˜ÛÛXÝŽ™XÏÏŠ
NÂˆ]ÜÚ][ÛœÈH[]WÝ\WÛ^[Ý]ÜÜÚ][ÛœÊ	™[]Y\ËKŠNÂˆ]š\œÝÜ›Ý×ØÙ[\ˆH
ÜÚ][ÛœÖÉ™[]Y\ÖÌKšYKŒ
ÈÜÚ][ÛœÖÉ™[]Y\ÖÌ—KšYKŒ
HÈ‹ŒÂˆ\ÜÙ\J
ÜÚ][ÛœÖÉ™[]Y\ÖÌ×KšYKŒHš\œÝÜ›Ý×ØÙ[\ŠK˜XœÊ
HŒÌŽŽ‘TÒSÓŠNÂˆB‚ˆÖÝ\ÝBˆ›ˆÙ[Ù\ÚX×Û^Y\œ×Ø\™WÝ[™\™XÝYØ[™ÚYÛ›Ü™WÜ\˜[[Ø[™Ù\ØÛÛ›™XÝYÛ[šÜÊ
HÂˆ][]Y\ÈH™XÈVÂˆ^[Ý]Ù[]JÙ[\ˆ‹”T”ÓÓˆ‹˜[ÙJKˆ^[Ý]Ù[]J‘š\œÝÜ‹”T”ÓÓˆ‹˜[ÙJKˆ^[Ý]Ù[]J”ÙXÛÛ™Ü‹“ÐÐUSÓˆ‹˜[ÙJKˆ^[Ý]Ù[]J’\Û[™‹“Ô‘ÐS’VUSÓˆ‹˜[ÙJKˆ^[Ý]Ù[]J’\Û[™™ZYÚ›Üˆ‹”T”ÓÓˆ‹˜[ÙJKˆNÂˆ][šÈHœ›ÛKË\™XÝYÝ\\ŽŽ“[šÈÂˆœ›ÛKˆËˆÛÛ›™XÝ[Û—ÚYˆ]ZYŽ›™]×Ý

K×ÜÝš[™Ê
KˆX™[ˆTÔÓÐÒPUQÒU‹š[Ê
Kˆ]NˆÝš[™ÎŽ›™]Ê
KˆÛÛ™šY[˜ÙNˆ‹ˆ\™XÝYˆ›Ý\ÎˆÝš[™ÎŽ›™]Ê
KˆÛÝ\˜ÙWÛ›Ý\ÎˆÝš[™ÎŽ›™]Ê
KˆÛÝ\˜ÙWÜ™Y™\™[˜ÙNˆÝš[™ÎŽ›™]Ê
Kˆ[™Ù\ÝÜÛÝ\˜ÙNˆ›Û™Kˆ]šX]\Îˆ™XÎŽ›™]Ê
KˆNÂˆ]]]Ø\ÙHHÝ\\ŽŽ™[[×ØØ\ÙJ
NÂˆØ\ÙK™[]Y\ÈH[]Y\Ë˜ÛÛ™J
NÂˆØ\ÙK›[šÜÈH™XÈVÂˆ[šÊ[]Y\ÖÌKšY[]Y\ÖÌWKšYYJKˆ[šÊ[]Y\ÖÌKšY[]Y\ÖÌWKšY˜[ÙJKˆ[šÊ[]Y\ÖÌWKšY[]Y\ÖÌ—KšYYJKˆ[šÊ[]Y\ÖÌKšY[]Y\ÖÌKšYYJKˆ[šÊ[]Y\ÖÌ×KšY[]Y\ÖÍKšYYJKˆNÂˆ][˜[^™HHÜšYÚ[ŸÂˆÝ\\ŽŽœ›Þ[Z]NŽ˜[˜[^™JˆØ\ÙK™[]Y\Âˆš]\Š
Bˆ›X\
[]_
[]KšY[]K›˜[YK˜\×ÜÝŠ
JJKˆØ\ÙK›[šÜÂˆš]\Š
Bˆ›X\
[šß
[šË™œ›ÛK[šËË[šË™\™XÝY
JKˆÜšYÚ[‹ˆ
BˆNÂˆ][˜[\Ú\ÈH[˜[^™J[]Y\ÖÌKšY
NÂˆ\ÜÙ\Ù\HJˆ[˜[\Ú\Ë›^Y\œËˆ™XÈVÝ™XÈVÙ[]Y\ÖÌWKšYK™XÈVÙ[]Y\ÖÌ—KšYWBˆ
NÂˆ\ÜÙ\J[˜[^™J]ZYŽ›™]×Ý

JK›^Y\œËš\×Ù[\J
JNÂˆB‚ˆÖÝ\ÝBˆ›ˆ™]ÛÜš×Ø[˜[\Ú\×Ú[˜[Y][Û—Ù\ØØ\™×ØWØØXÚYÛY]ÙØØ\™

HÂˆ]]]\HÝ\\ŽŽ\Ž™Y˜][

NÂˆ\˜[˜[\Ú\×ÛY]ÙØØ\™HÛÛYJ
ˆ\˜Ø\ÙK˜XÝ]™WØÚ\ÚYˆÝ\\ŽŽ“™]ÛÜšÐ[˜[\Ú\ÓY]ÙØ\™Âˆ[]WØÛÝ[ˆKˆ‹‘Y˜][Ž™Y˜][

BˆKˆ
JNÂˆ\˜ÛÛ[][š]WØ[˜[\Ú\ÈHÛÛYJÝŽœÞ[˜ÎŽ\˜ÎŽ›™]ÊÝ\\ŽŽÛÛ[][š]P[˜[\Ú\ÈÂˆÜ›Ý\Îˆ™XÈVÝ™XÈVÕ]ZYŽ›™]×Ý

WWKˆ[\˜XÝ[ÛœÎˆ™XÎŽ›™]Ê
Kˆ›ÞY\Îˆ™XÎŽ›™]Ê
Kˆ‹‘Y˜][Ž™Y˜][

BˆJJNÂˆ\›™]ÛÜš×Ü›Þ[Z]WØ[˜[\Ú\ÈHÛÛYJ
ˆ\˜Ø\ÙK˜XÝ]™WØÚ\ÚYˆÝŽœÞ[˜ÎŽ\˜ÎŽ›™]ÊÝ\\ŽŽœ›Þ[Z]NŽ[˜[\Ú\ÎŽ™Y˜][

JKˆ
JNÂˆ\œÙ[XÝYÜ›Þ[Z]WÚ[\˜XÝ[ÛˆHÛÛYJ
JJNÂ‚ˆ\š[˜[Y]WÛ™]ÛÜš×ÙÜ›Ý\Ê
NÂ‚ˆ\ÜÙ\J\˜[˜[\Ú\×ÛY]ÙØØ\™š\×Û›Û™J
JNÂˆ\ÜÙ\J\˜ÛÛ[][š]WØ[˜[\Ú\Ëš\×Û›Û™J
JNÂˆ\ÜÙ\J\›™]ÛÜš×Ü›Þ[Z]WØ[˜[\Ú\Ëš\×Û›Û™J
JNÂˆ\ÜÙ\J\œÙ[XÝYÜ›Þ[Z]WÚ[\˜XÝ[Û‹š\×Û›Û™J
JNÂˆB‚ˆÖÝ\ÝBˆ›ˆ[X™]XØ[ÙÜšYÝ˜XÚÜ×ÝWØÚ\ØØ[˜\×Ø\ÜXÝ

HÂˆ]
˜\œ›Ý×ØÛÛ[[œË˜\œ›Ý×Ü›ÝÜÊHHÜšYÛ^[Ý]Ù[Y[œÚ[ÛœÊŒÍJNÂˆ]
ÚYWØÛÛ[[œËÚYWÜ›ÝÜÊHHÜšYÛ^[Ý]Ù[Y[œÚ[ÛœÊŒ‹JNÂˆ\ÜÙ\JÚYWØÛÛ[[œÈˆ˜\œ›Ý×ØÛÛ[[œÊNÂˆ\ÜÙ\JÚYWÜ›ÝÜÈ˜\œ›Ý×Ü›ÝÜÊNÂˆ\ÜÙ\Ù\HJÜšYÛ^[Ý]Ù[Y[œÚ[ÛœÊ‹JK

JNÂˆ\ÜÙ\Ù\HJˆÜšYÛ^[Ý]Ù[Y[œÚ[ÛœÊKŒÌŽŽ“SŠKˆÜšYÛ^[Ý]Ù[Y[œÚ[ÛœÊKKŠBˆ
NÂˆB‚ˆÖÝ\ÝBˆ›ˆÛÛ›™XÝ[Û—ØÝ\™WÚ\×Ùš[š]WÙ[™Ú[×Ø[™Ø™[™×Ù›Ü—Ü\˜[[Û[™\Ê
HÂˆ]Ý\HYÝZNŽœÜÌŠŒÌŒ
NÂˆ][™HYÝZNŽœÜÌŠŒMÌŒ
NÂˆ]Ù[\ˆHÝ\\ŽŽ˜ÛÛ›™XÝ[Û—ØÝ\™WÜÚ[ÊÝ\[™Œ˜[ÙJNÂˆ]\\—Û[™HHÝ\\ŽŽ˜ÛÛ›™XÝ[Û—ØÝ\™WÜÚ[ÊÝ\[™L‹Œ˜[ÙJNÂˆ\ÜÙ\Ù\HJÙ[\‹™š\œÝ

KÛÛYJ	œÝ\
JNÂˆ\ÜÙ\Ù\HJÙ[\‹›\Ý

KÛÛYJ	™[™
JNÂˆ\ÜÙ\Ù\HJ\\—Û[™K™š\œÝ

KÛÛYJ	œÝ\
JNÂˆ\ÜÙ\Ù\HJ\\—Û[™K›\Ý

KÛÛYJ	™[™
JNÂˆ\ÜÙ\JˆÙ[\‚ˆš]\Š
Bˆ˜[
Ú[Ú[žš\×Ùš[š]J
H	‰ˆÚ[žKš\×Ùš[š]J
JBˆ
NÂˆ\ÜÙ\Û™HJÙ[\–ÎK\\—Û[™VÎJNÂˆB‚ˆÖÝ\ÝBˆ›ˆÛÛ›™XÝ[Û—ØÝ\™WØÛÛ›ÛØ›Ý[™×Ù[˜ÛÜÙWÙ]™\žWÜØ[\YÜ›Ý]WÜÚ[

HÂˆ]Ø\Ù\ÈHÂˆ
YÝZNŽœÜÌŠŒŒÌŒ
KYÝZNŽœÜÌŠÎŒŒŒ
KŒ˜[ÙJKˆ
ˆYÝZNŽœÜÌŠŒŒÌŒ
KˆYÝZNŽœÜÌŠÎŒŒŒ
KˆÌ‹Œˆ˜[ÙKˆ
Kˆ
ˆYÝZNŽœÜÌŠLŒŒMŒ
KˆYÝZNŽœÜÌŠLŒŒMŒ
KˆNŒˆYKˆ
Kˆ
ˆYÝZNŽœÜÌŠLŒŒMŒ
KˆYÝZNŽœÜÌŠLŒŒMŒ
KˆMMŒˆ˜[ÙKˆ
KˆNÂˆ›Üˆ
Ý\[™[™K\×ÜÙ[—ÛÛÜ
H[ˆØ\Ù\ÈÂˆ]›Ý[™ÈHÝ\\ŽŽ˜ÛÛ›™XÝ[Û—ØÝ\™WØÛÛ›ÛØ›Ý[™ÊÝ\[™[™K\×ÜÙ[—ÛÛÜ
NÂˆ]Ú[ÈHÝ\\ŽŽ˜ÛÛ›™XÝ[Û—ØÝ\™WÜÚ[ÊÝ\[™[™K\×ÜÙ[—ÛÛÜ
NÂˆ\ÜÙ\JˆÚ[Ëš]\Š
K˜[
Ú[›Ý[™Ë˜ÛÛZ[œÊ
œÚ[
JKˆ˜Ý\™HÚ[\ØØ\YÛÛœÙ\˜]]™H›Ý[™ÎˆØ›Ý[™ÎßH‚ˆ
NÂˆBˆB‚ˆÖÝ\ÝBˆ›ˆØÚ[XWØY\][Û—Ü™Y™\™[˜ÙWÙ^ÛY\×ÝÜ˜\YÜ]Y\žWØÛÛ^

HÂˆ]\œ›ÜˆH”ÔSS‘ÑTÕRSQ0­È›ÈÝXÚÛÛ[[Žˆ]™[Ù]H[ˆÑSPÕ]™[Ù]H”“ÓHÛÛ›™XÝ[Û—ÛØœÙ\˜][ÛœÈ]Ù™œÙ]NHŽÂˆ\ÜÙ\Ù\HJˆÝ\\ŽŽœÜ[ÜØÚ[XWØY\][Û—ÚÚ[™
\œ›ÜŠKˆÛÛYJ›Z\ÜÚ[™×ØÛÛ[[ˆŠBˆ
NÂˆ\ÜÙ\Ù\HJˆÝ\\ŽŽœÜ[ÜØÚ[XWØY\][Û—Ü™Y™\™[˜ÙJ\œ›ÜŠK˜\×Ù\™YŠ
KˆÛÛYJ™]™[Ù]HŠBˆ
NÂˆ\ÜÙ\Ù\HJˆÝ\\ŽŽœÜ[ÜØÚ[XWØY\][Û—Ü™Y™\™[˜ÙJ››ÈÝXÚX›NˆÛÛ›™XÝ[Û—ÛØœÙ\˜][ÛœÈŠKˆÛÛYJ˜ÛÛ›™XÝ[Û—ÛØœÙ\˜][ÛœÈ‹×ÛÝÛ™Y

JBˆ
NÂˆ]]Z[ÈHÝ\\ŽŽœÜ[ÜØÚ[XWØY\][Û—Ù]Z[Ê\œ›ÜŠK[Ü˜\

NÂˆ\ÜÙ\Ù\HJ]Z[ËšÚ[™›Z\ÜÚ[™×ØÛÛ[[ˆŠNÂˆ\ÜÙ\Ù\HJ]Z[Ëœ™Y™\™[˜ÙK˜\×Ù\™YŠ
KÛÛYJ™]™[Ù]HŠJNÂˆ\ÜÙ\Ù\HJˆ]Z[Ëš[˜\×Ù\™YŠ
KˆÛÛYJˆHÛÝ\˜ÙHØÚ[XHX^H]™HÚ[™ÙYÈ[œÜXÝHÔS]HØÚ[XK™XZ[ÜˆY]H]Y\žK[ˆ˜[Y]H]™Y›Ü™HØ]š[™È‚ˆ
Bˆ
NÂˆB‚ˆÖÝ\ÝBˆ›ˆÜ[ÜØÚ[XWÜ™\Z\—ÜÝYÙÙ\Ý[Ûœ×Ü˜[š×Ü]X[YšYYÛX]Ú\×Ø[™ÜÝ^WØ›Ý[™Y

HÂˆ]ØÚ[XHHÙ\™WÚœÛÛŽŽšœÛÛˆJÂˆÈ›˜[YHŽˆ›Y\ÜØYÙ\È‹˜ÛÛ[[œÈŽ–ÞÈ›˜[YHŽˆ™]™[Ù]HŸKÈ›˜[YHŽˆœÙ[™\ˆŸW_KˆÈ›˜[YHŽˆ˜\˜Ú]™H‹˜ÛÛ[[œÈŽ–ÞÈ›˜[YHŽˆ™]™[Ù]HŸKÈ›˜[YHŽˆ™]™[Ù^HŸW_KˆÈ›˜[YHŽˆ˜œ›ÚÙ[—ÝšY]È‹š[œÜXÝ[Û—Ù\œ›ÜˆŽˆ[˜]˜Z[X›H‹˜ÛÛ[[œÈŽ–ÞÈ›˜[YHŽˆ™]™[Ù]HŸW_BˆJNÂˆ]Ø[™Y]\ÈHÝ\\ŽŽœÜ[ÜØÚ[XWÜ™\Z\—ØØ[™Y]\ÊˆØÚ[XK˜\×Ø\œ˜^J
K[Ü˜\

Kˆ›Z\ÜÚ[™×ØÛÛ[[ˆ‹ˆ›Y\ÜØYÙ\Ë™]™[Ù]‹ˆÛÛYJ›Y\ÜØYÙ\ÈŠKˆKˆ
NÂˆ\ÜÙ\Ù\HJˆØ[™Y]\Ë™š\œÝ

K›X\
Ø[™Y]_Ø[™Y]KŒK˜\×ÜÝŠ
JKˆÛÛYJ›Y\ÜØYÙ\ÈŠBˆ
NÂˆ\ÜÙ\Ù\HJˆØ[™Y]\Ë™š\œÝ

K›X\
Ø[™Y]_Ø[™Y]KŒ‹˜\×ÜÝŠ
JKˆÛÛYJ™]™[Ù]HŠBˆ
NÂˆ\ÜÙ\JˆXØ[™Y]\Âˆš]\Š
Bˆ˜[žJØ[™Y]_Ø[™Y]KŒHOH˜œ›ÚÙ[—ÝšY]ÈŠBˆ
NÂˆ\ÜÙ\JØ[™Y]\Ë›[Š
HHJNÂˆ]›Ý[™YHÝ\\ŽŽœÜ[ÜØÚ[XWÜ™\Z\—ØØ[™Y]\ÊˆØÚ[XK˜\×Ø\œ˜^J
K[Ü˜\

Kˆ›Z\ÜÚ[™×ØÛÛ[[ˆ‹ˆ›Y\ÜØYÙ\Ë™]™[Ù]‹ˆÛÛYJ›Y\ÜØYÙ\ÈŠKˆKˆ
NÂˆ\ÜÙ\Ù\HJ›Ý[™Y›[Š
KJNÂˆB‚ˆÖÝ\ÝBˆ›ˆÜ[ÜØÚ[XWÜ™\Z\—Ø[XšYÝ[Ý\×ØÛÛ[[—Û\Ý×Ù^XÝÝ\ØX›WÛØš™XÝÊ
HÂˆ]ØÚ[XHHÙ\™WÚœÛÛŽŽšœÛÛˆJÂˆÈ›˜[YHŽˆ›Y\ÜØYÙ\È‹˜ÛÛ[[œÈŽ–ÞÈ›˜[YHŽˆœÙ[™\ˆŸKÈ›˜[YHŽˆœÙ[™\œÈŸW_KˆÈ›˜[YHŽˆ˜ÛÛXÝÈ‹˜ÛÛ[[œÈŽ–ÞÈ›˜[YHŽˆœÙ[™\ˆŸW_BˆJNÂˆ]Ø[™Y]\ÈHÝ\\ŽŽœÜ[ÜØÚ[XWÜ™\Z\—ØØ[™Y]\ÊˆØÚ[XK˜\×Ø\œ˜^J
K[Ü˜\

Kˆ˜[XšYÝ[Ý\×ØÛÛ[[ˆ‹ˆœÙ[™\ˆ‹ˆ›Û™KˆKˆ
NÂˆ\ÜÙ\Ù\HJØ[™Y]\Ë›[Š
KŠNÂˆ\ÜÙ\JØ[™Y]\Ëš]\Š
K˜[
Ø[™Y]_Ø[™Y]KŒˆOHœÙ[™\ˆŠJNÂˆB‚ˆÖÝ\ÝBˆ›ˆÜ[ÜØÚ[XWÜ™\Z\—ÛZ\ÜÚ[™×ÝX›WÛX]Ú\×Û™X\˜žWÛ˜[Y\Ê
HÂˆ]ØÚ[XHHÙ\™WÚœÛÛŽŽšœÛÛˆJÂˆÈ›˜[YHŽˆ˜ÛÛ›™XÝ[Û—ÛØœÙ\˜][ÛœÈŸKˆÈ›˜[YHŽˆ[œ™[]YÛÛ™×ÝX›HŸBˆJNÂˆ]Ø[™Y]\ÈHÝ\\ŽŽœÜ[ÜØÚ[XWÜ™\Z\—ØØ[™Y]\ÊˆØÚ[XK˜\×Ø\œ˜^J
K[Ü˜\

Kˆ›Z\ÜÚ[™×ÝX›H‹ˆ˜ÛÛ›™XÝ[Û—ÛØœÙ\˜][Ûˆ‹ˆ›Û™KˆKˆ
NÂˆ\ÜÙ\Ù\HJˆØ[™Y]\Ë™š\œÝ

K›X\
Ø[™Y]_Ø[™Y]KŒK˜\×ÜÝŠ
JKˆÛÛYJ˜ÛÛ›™XÝ[Û—ÛØœÙ\˜][ÛœÈŠBˆ
NÂˆB‚ˆÖÝ\ÝBˆ›ˆYØXÞWØ]]ÛX][Û—Ü[œ×Ù\š]™WÜØÚ[XWØY\][Û—Ùœ›ÛWÛY\ÜØYÙJ
HÂˆ][ŽˆÝ\\ŽŽ]]ÛX][Û”[ˆHÙ\™WÚœÛÛŽŽ™œ›ÛWÝ˜[YJÙ\™WÚœÛÛŽŽšœÛÛˆJÂˆš›Ø—ÚYŽˆ]ZYŽ›š[

Kˆš›Ø—Û˜[YHŽˆ“YØXÞHÔS›Øˆ‹ˆœÝ\YØ]ŽˆŒŒ‹LKLUŒŒˆ‹ˆ™š[š\ÚYØ]ŽˆŒŒ‹LKLUŒŒVˆ‹ˆœÝXØÙ\ÜÈŽˆ˜[ÙKˆ›Y\ÜØYÙHŽˆ”ÔSS‘ÑTÕRSQ0­È›ÈÝXÚÛÛ[[ŽˆÛÙ]™[Ù]H[ˆÑSPÕÛÙ]™[Ù]H”“ÓHØœÙ\˜][ÛœÈ]Ù™œÙ]Lˆ‚ˆJJBˆ[Ü˜\

NÂˆ\ÜÙ\J[‹œØÚ[XWØY\][Û‹š\×Û›Û™J
JNÂˆ\ÜÙ\Ù\HJˆÝ\\ŽŽ˜]]ÛX][Û—Ü[—ÜØÚ[XWØY\][Û—ÚÚ[™
	œ[ŠKˆÛÛYJ›Z\ÜÚ[™×ØÛÛ[[ˆŠBˆ
NÂˆ\ÜÙ\Ù\HJˆÝ\\ŽŽ˜]]ÛX][Û—Ü[—ÜØÚ[XWØY\][Û—Ü™Y™\™[˜ÙJ	œ[ŠK˜\×Ù\™YŠ
KˆÛÛYJ›ÛÙ]™[Ù]HŠBˆ
NÂˆB‚ˆÖÝ\ÝBˆ›ˆÛÜœ™XÝ™\Ü×Ùš^\™WÜ›Ý]\×ØWÝš\ÚX›WÜÙ[—ÛÛÜ

HÂˆ]Ø\ÙNˆØ\ÙQš[HBˆÙ\™WÚœÛÛŽŽ™œ›ÛWÜÝŠ[˜ÛYWÜÝˆJ‹‹‹Ùš^\™\ËØÚ\ØÛÜœ™XÝ™\ÜË˜Ø\ÙKšœÛÛˆŠJBˆ™^XÝ
˜ÚXÚÙYZ[ˆÚ\ÛÜœ™XÝ™\ÜÈš^\™H\ÈH˜[YØ\ÙHŠNÂˆ][™\ÈHÝ\\ŽŽ›[š×Û[™WÛÙ™œÙ]Ê	˜Ø\ÙJNÂ‚ˆ]ÛÜÚ[™^HØ\ÙBˆ›[šÜÂˆš]\Š
BˆœÜÚ][ÛŠ[šß[šË™œ›ÛHOH[šËÊBˆ™^XÝ
™š^\™HÛÛZ[œÈHÙ[‹[ÛÜŠNÂˆ]ÛÜÛ[™HH[™\ÖÛÛÜÚ[™^NÂˆ\ÜÙ\JÛÜÛ[™Kš\×Ùš[š]J
H	‰ˆÛÜÛ[™HˆŒ
NÂˆ]ÛÜÜÝ\HYÝZNŽœÜÌŠLŒLŒŒ
NÂˆ]ÛÜÜÚ[ÈHÝ\\ŽŽ˜ÛÛ›™XÝ[Û—ØÝ\™WÜÚ[ÊÛÜÜÝ\ÛÜÜÝ\ÛÜÛ[™KYJNÂˆ\ÜÙ\Ù\HJÛÜÜÚ[Ë™š\œÝ

KÛÛYJ	›ÛÜÜÝ\
JNÂˆ\ÜÙ\Ù\HJÛÜÜÚ[Ë›\Ý

KÛÛYJ	›ÛÜÜÝ\
JNÂˆ\ÜÙ\JˆÛÜÜÚ[Âˆš]\Š
Bˆ˜[
Ú[Ú[žš\×Ùš[š]J
H	‰ˆÚ[žKš\×Ùš[š]J
JBˆ
NÂˆ\ÜÙ\JˆÛÜÜÚ[Âˆš]\Š
Bˆ˜[žJÚ[Ú[™\Ý[˜ÙJÛÜÜÝ\
HˆKŒ
Bˆ
NÂˆ]YÚ\ÝÛÛÜÜÚ[HÛÜÜÚ[Âˆš]\Š
Bˆ›X\
Ú[Ú[žJBˆ™›Û
ŒÌŽŽ’S‘’S’UKŒÌŽŽ›Z[ŠNÂˆ\ÜÙ\JYÚ\ÝÛÛÜÜÚ[ÛÜÜÝ\žHHLŒ
NÂ‚ˆ]ÛÚ[˜ÚY[Ù\Ý[˜ÝÜ›Ý]HBˆÝ\\ŽŽ˜ÛÛ›™XÝ[Û—ØÝ\™WÜÚ[ÊÛÜÜÝ\ÛÜÜÝ\ÛÜÛ[™K˜[ÙJNÂˆ\ÜÙ\Û™HJÛÜÜÚ[ÖÎKÛÚ[˜ÚY[Ù\Ý[˜ÝÜ›Ý]VÎJNÂˆ\ÜÙ\JÛÚ[˜ÚY[Ù\Ý[˜ÝÜ›Ý]VÎKžˆÛÜÜÝ\ž
NÂ‚ˆ›Üˆ
›Ý]K\×ÜÙ[—ÛÛÜ
H[ˆÊ	›ÛÜÜÚ[ËYJK
	˜ÛÚ[˜ÚY[Ù\Ý[˜ÝÜ›Ý]K˜[ÙJWHÂˆ]X™[ØÙ[\ˆBˆÝ\\ŽŽ˜ÛÛ›™XÝ[Û—ÛX™[ÜÜÚ][ÛŠ›Ý]K\×ÜÙ[—ÛÛÜÛÜÛ[™KKŒ
NÂˆ]X™[Ø›Ý[™ÈHYÝZNŽ”™XÝŽ™œ›ÛWØÙ[\—ÜÚ^™JX™[ØÙ[\‹YÝZNŽ™XÌŠLLŒNŒ
JNÂˆ\ÜÙ\J›Ý]Kš]\Š
K˜[
Ú[[X™[Ø›Ý[™Ë˜ÛÛZ[œÊ
œÚ[
JJNÂˆB‚ˆ]]]ÛÚ[˜ÚY[Û[šÈHØ\ÙK›[šÜÖÛÛÜÚ[™^K˜ÛÛ™J
NÂˆÛÚ[˜ÚY[Û[šË™œ›ÛHHØ\ÙK™[]Y\ÖÌKšYÂˆÛÚ[˜ÚY[Û[šËÈHØ\ÙK™[]Y\ÖÌWKšYÂˆ]ÛÚ[˜ÚY[ÜÜÚ][ÛˆHYÝZNŽœÜÌŠŒŒŒŒ
NÂˆ]ÛÚ[˜ÚY[ÜÜÚ][ÛœÈHÝŽ˜ÛÛXÝ[ÛœÎŽ’\ÚX\Ž™œ›ÛJÂˆ
ÛÚ[˜ÚY[Û[šË™œ›ÛKÛÚ[˜ÚY[ÜÜÚ][ÛŠKˆ
ÛÚ[˜ÚY[Û[šËËÛÚ[˜ÚY[ÜÜÚ][ÛŠKˆJNÂˆ]ÛÚ[˜ÚY[Û[™HHÌNŒNÂˆ]ÛÚ[˜ÚY[ÜÚ[ÈHÝ\\ŽŽ˜ÛÛ›™XÝ[Û—ØÝ\™WÜÚ[ÊˆÛÚ[˜ÚY[ÜÜÚ][Û‹ˆÛÚ[˜ÚY[ÜÜÚ][Û‹ˆÛÚ[˜ÚY[Û[™VÌKˆ˜[ÙKˆ
NÂˆ\ÜÙ\Ù\HJˆÝ\\ŽŽ›™X\™\ÝÛ[š×Ú[™^Ø]ÜÜÚ][ÛŠˆ	–ØÛÚ[˜ÚY[Û[š×Kˆ	˜ÛÚ[˜ÚY[ÜÜÚ][ÛœËˆ	˜ÛÚ[˜ÚY[Û[™KˆÛÚ[˜ÚY[ÜÚ[ÖÎKˆKŒˆŒ‹Œˆ
KˆÛÛYJ
Kˆ™\Ý[˜ÝÛÚ[˜ÚY[[™Ú[È™[XZ[ˆHš\ÚX›KÙ[XÝX›H›Û‹\Ù[ˆ™[][ÛœÚ\‚ˆ
NÂ‚ˆ]
\œ›Ý×Ý\\œ›Ý×Ý[™Ù[
HBˆÝ\\ŽŽ˜ÛÛ›™XÝ[Û—Ø\œ›ÝÚXY
	›ÛÜÜÚ[ËYKKŒ
K[Ü˜\

NÂˆ\ÜÙ\JÛÜÜÚ[Ë˜ÛÛZ[œÊ	˜\œ›Ý×Ý\
JNÂˆ\ÜÙ\J\œ›Ý×Ý[™Ù[žš\×Ùš[š]J
H	‰ˆ\œ›Ý×Ý[™Ù[žKš\×Ùš[š]J
JNÂˆ\ÜÙ\J
\œ›Ý×Ý[™Ù[›[™Ý

HHKŒ
K˜XœÊ
HŒJNÂ‚ˆ]]][]WÜÜÚ][ÛœÎˆÝŽ˜ÛÛXÝ[ÛœÎŽ’\ÚX\]ZYYÝZNŽ”ÜÌˆHØ\ÙBˆ™[]Y\Âˆš]\Š
Bˆ™[[Y\˜]J
Bˆ›X\

[™^[]J_
[]KšYYÝZNŽœÜÌŠLŒ
È[™^\ÈŒÌˆ
ˆÌŒLŒ
JJBˆ˜ÛÛXÝ

NÂˆ[]WÜÜÚ][ÛœËš[œÙ\
Ø\ÙK›[šÜÖÛÛÜÚ[™^K™œ›ÛKÛÜÜÝ\
NÂˆ]›Ý]WÛ[™\ÈHÝ\\ŽŽ™Ù[ÛY]šX×Û[š×Û[™WÛÙ™œÙ]Ê	˜Ø\ÙK	™[]WÜÜÚ][ÛœË	›[™\ÊNÂˆ]Ú[\ˆHÛÜÜÚ[ÖÌL—NÂˆ][]WÚ[™XÙ\ÎˆÝŽ˜ÛÛXÝ[ÛœÎŽ’\ÚX\]ZY\Ú^™OˆHØ\ÙBˆ™[]Y\Âˆš]\Š
Bˆ™[[Y\˜]J
Bˆ›X\

[™^[]J_
[]KšY[™^
JBˆ˜ÛÛXÝ

NÂˆ\ÜÙ\JˆÝ\\ŽŽ˜Ú\Û[š×ØÞXÛWØØ[™Y]\Êˆ	˜Ø\ÙKˆ	™[]WÜÜÚ][ÛœËˆ	™[]WÚ[™XÙ\Ëˆ	œ›Ý]WÛ[™\ËˆÚ[\‹ˆKŒˆ
Bˆ˜ÛÛZ[œÊ	›ÛÜÚ[™^
Bˆ
NÂˆ\ÜÙ\Ù\HJˆÝ\\ŽŽ›™X\™\ÝÛ[š×Ú[™^Ø]ÜÜÚ][ÛŠˆ	˜Ø\ÙK›[šÜËˆ	™[]WÜÜÚ][ÛœËˆ	œ›Ý]WÛ[™\ËˆÚ[\‹ˆKŒˆŒ‹Œˆ
KˆÛÛYJÛÜÚ[™^
KˆœÚ[\ˆÛˆHÙ[‹[ÛÜ›Ý]HÙ[XÝÈ]È^XÝ™[][ÛœÚ\™XÛÜ™‚ˆ
NÂˆB‚ˆÖÝ\ÝBˆ›ˆ™\\™YØÚ\Ý™XÝÜ—ÙÙ[ÛY]žWÛX]Ú\×Ù\™XÝÛ[™WØ[™ÜÜÚ][Û—ØØ[Ý[][ÛŠ
HÂˆ]Ø\ÙNˆØ\ÙQš[HBˆÙ\™WÚœÛÛŽŽ™œ›ÛWÜÝŠ[˜ÛYWÜÝˆJ‹‹‹Ùš^\™\ËØÚ\ØÛÜœ™XÝ™\ÜË˜Ø\ÙKšœÛÛˆŠJBˆ™^XÝ
˜ÚXÚÙYZ[ˆÚ\š^\™H\È˜[YŠNÂˆ]™XÝHYÝZNŽ”™XÝŽ™œ›ÛWÛZ[—ÜÚ^™JYÝZNŽœÜÌŠLŒŒŒ
KYÝZNŽ™XÌŠLŒŒŒ
JNÂˆ]›ÛÛHHKŒÍNÂˆ][ˆHYÝZNŽ™XÌŠMËŒNKŒ
NÂˆ]™\\™YHÝ\\ŽŽ˜Ú\Ý™XÝÜ—ÙÙ[ÛY]žJ	˜Ø\ÙK™XÝ›ÛÛK[ŠNÂˆ]^XÝYÜÜÚ][ÛœÎˆÝŽ˜ÛÛXÝ[ÛœÎŽ’\ÚX\]ZYYÝZNŽ”ÜÌˆHØ\ÙBˆ™[]Y\Âˆš]\Š
Bˆ›X\
[]_Âˆ]˜\ÙHHYÝZNŽœÜÌŠˆ™XÝ›Y

H
È[]Kž
ˆ™XÝÚY

Kˆ™XÝÜ

H
È[]KžH
ˆ™XÝšZYÚ

Kˆ
NÂˆ
ˆ[]KšYˆ™XÝ˜Ù[\Š
H
È
˜\ÙHH™XÝ˜Ù[\Š
JH
ˆ›ÛÛH
È[‹ˆ
BˆJBˆ˜ÛÛXÝ

NÂˆ]^XÝYÛ[™\ÈHÝ\\ŽŽ›[š×Û[™WÛÙ™œÙ]Ê	˜Ø\ÙJNÂˆ]^XÝYÜ›Ý]\ÈBˆÝ\\ŽŽ™Ù[ÛY]šX×Û[š×Û[™WÛÙ™œÙ]Ê	˜Ø\ÙK	™^XÝYÜÜÚ][ÛœË	™^XÝYÛ[™\ÊNÂˆ\ÜÙ\Ù\HJ™\\™Y›[š×Û[™\Ë^XÝYÛ[™\ÊNÂˆ\ÜÙ\Ù\HJ™\\™Y™[]WÜÜÚ][ÛœË^XÝYÜÜÚ][ÛœÊNÂˆ\ÜÙ\Ù\HJ™\\™Yœ›Ý]WÛ[™\Ë^XÝYÜ›Ý]\ÊNÂˆB‚ˆÖÝ\ÝBˆ›ˆÚ\Û[š×Ü›Ý]WØÝ[[™×Ü™\Ù\™\×ØÜ›ÜÜÚ[™Ü×Ø[™Û™X\˜žWÙXÛÜ˜][ÛœÊ
HÂˆ]šY]ÜÜHYÝZNŽ”™XÝŽ™œ›ÛWÛZ[—ÛX^
YÝZNŽœÜÌŠŒŒ
KYÝZNŽœÜÌŠLŒŒŒ
JNÂˆ]Ù™œØÜ™Y[—ÛX™[BˆYÝZNŽ”™XÝŽ™œ›ÛWØÙ[\—ÜÚ^™JYÝZNŽœÜÌŠLLÌŒLLÌŒ
KYÝZNŽ™XÌŠLLŒNŒ
JNÂˆ\ÜÙ\JÝ\\ŽŽ˜Ú\Û[š×Ü›Ý]WÛX^WÚ[\œÙXÝÝšY]ÜÜ
ˆ	–ÙYÝZNŽœÜÌŠMLŒÌŒ
KYÝZNŽœÜÌŠWÍŒÌŒ
WKˆÙ™œØÜ™Y[—ÛX™[ˆˆšY]ÜÜˆKŒˆ
JNÂˆ]Ý\™YØÜ›ÜÜÚ[™ÈHÝ\\ŽŽ˜ÛÛ›™XÝ[Û—ØÝ\™WÜÚ[ÊˆYÝZNŽœÜÌŠLÌŒÌŒ
KˆYÝZNŽœÜÌŠWÌŒŒÌŒ
KˆMLŒˆ˜[ÙKˆ
NÂˆ\ÜÙ\JÝ\\ŽŽ˜Ú\Û[š×Ü›Ý]WÛX^WÚ[\œÙXÝÝšY]ÜÜ
ˆ	˜Ý\™YØÜ›ÜÜÚ[™ËˆÙ™œØÜ™Y[—ÛX™[ˆˆšY]ÜÜˆKŒˆ
JNÂˆ\ÜÙ\JÝ\\ŽŽ˜Ú\Û[š×Ü›Ý]WÛX^WÚ[\œÙXÝÝšY]ÜÜ
ˆ	–ÂˆYÝZNŽœÜÌŠLÌŒLÌŒ
KˆYÝZNŽœÜÌŠLŒÌŒ
KˆYÝZNŽœÜÌŠWÌÌŒLŒ
KˆKˆÙ™œØÜ™Y[—ÛX™[ˆˆšY]ÜÜˆKŒˆ
JNÂˆ]Ý]ÚYWÛÛÜØÙ[\ˆHYÝZNŽœÜÌŠWÌŒÌŒ
NÂˆ]Ù[—ÛÛÜBˆÝ\\ŽŽ˜ÛÛ›™XÝ[Û—ØÝ\™WÜÚ[ÊÝ]ÚYWÛÛÜØÙ[\‹Ý]ÚYWÛÛÜØÙ[\‹LŒYJNÂˆ]ÛÜÝšY]ÜÜBˆYÝZNŽ”™XÝŽ™œ›ÛWÛZ[—ÛX^
YÝZNŽœÜÌŠMLŒLMŒŒ
KYÝZNŽœÜÌŠWÌLŒLLŒŒ
JNÂˆ\ÜÙ\JÝ\\ŽŽ˜Ú\Û[š×Ü›Ý]WÛX^WÚ[\œÙXÝÝšY]ÜÜ
ˆ	œÙ[—ÛÛÜˆYÝZNŽ”™XÝŽ™œ›ÛWØÙ[\—ÜÚ^™JˆÝ\\ŽŽ˜ÛÛ›™XÝ[Û—ÛX™[ÜÜÚ][ÛŠ	œÙ[—ÛÛÜYKLŒKŒ
KˆYÝZNŽ™XÌŠLLŒNŒ
Kˆ
KˆˆÛÜÝšY]ÜÜˆKŒˆ
JNÂˆ]YÚÛ[™WÛÛÜHÝ\\ŽŽ˜ÛÛ›™XÝ[Û—ØÝ\™WÜÚ[ÊˆYÝZNŽœÜÌŠŒÌŒ
KˆYÝZNŽœÜÌŠŒÌŒ
KˆMŒˆYKˆ
NÂˆ]YÚÛ[™WÛX™[HÝ\\ŽŽ˜ÛÛ›™XÝ[Û—ÛX™[ÜÜÚ][ÛŠ	šYÚÛ[™WÛÛÜYKMŒKŒ
NÂˆ]YÚÛ[™WÝšY]ÜÜHYÝZNŽ”™XÝŽ™œ›ÛWÛZ[—ÛX^
ˆYÝZNŽœÜÌŠYÚÛ[™WÛX™[žH‹ŒYÚÛ[™WÛX™[žHH‹Œ
KˆYÝZNŽœÜÌŠYÚÛ[™WÛX™[ž
È‹ŒYÚÛ[™WÛX™[žH
È‹Œ
Kˆ
NÂˆ\ÜÙ\JˆÝ\\ŽŽ˜Ú\Û[š×Ü›Ý]WÛX^WÚ[\œÙXÝÝšY]ÜÜ
ˆ	šYÚÛ[™WÛÛÜˆYÝZNŽ”™XÝŽ™œ›ÛWØÙ[\—ÜÚ^™JYÚÛ[™WÛX™[YÝZNŽ™XÌŠLLŒNŒ
JKˆˆYÚÛ[™WÝšY]ÜÜˆKŒˆ
Kˆ˜HYÚ[™HØ[››ÝÝ[]Èš\ÚX›HÙ[‹[ÛÜX™[‚ˆ
NÂˆ\ÜÙ\JˆÝ\\ŽŽ˜Ú\Û[š×Ü›Ý]WÛX^WÚ[\œÙXÝÝšY]ÜÜ
ˆ	–ÙYÝZNŽœÜÌŠWÌŒŒÌŒ
KYÝZNŽœÜÌŠWÌŒÌLŒ
WKˆYÝZNŽ”™XÝŽ™œ›ÛWØÙ[\—ÜÚ^™JYÝZNŽœÜÌŠMŒÌŒ
KYÝZNŽ™XÌŠLLŒNŒ
K
KˆˆšY]ÜÜˆKŒˆ
KˆHÛÛœÙ\˜]]™HX\™Ú[ˆ™]Z[œÈH™X\˜žHX™[Üˆ]šX]H›ÝÈ‚ˆ
NÂˆ\ÜÙ\J\Ý\\ŽŽ˜Ú\Û[š×Ü›Ý]WÛX^WÚ[\œÙXÝÝšY]ÜÜ
ˆ	–ÙYÝZNŽœÜÌŠWÌÌŒÌŒ
KYÝZNŽœÜÌŠWÍŒÌLŒ
WKˆYÝZNŽ”™XÝŽ™œ›ÛWØÙ[\—ÜÚ^™JYÝZNŽœÜÌŠWÌÍLŒÌŒ
KYÝZNŽ™XÌŠLLŒNŒ
JKˆˆšY]ÜÜˆKŒˆ
JNÂˆ\ÜÙ\JÝ\\ŽŽ˜Ú\Û[š×Ü›Ý]WÛX^WÚ[\œÙXÝÝšY]ÜÜ
ˆ	–×KˆÙ™œØÜ™Y[—ÛX™[ˆˆšY]ÜÜˆKŒˆ
JNÂˆB‚ˆÖÝ\ÝBˆ›ˆÛÚ[˜ÚY[ÜÜÚ][Û—Û[šÜ×ÙÙ]Ù\Ý[˜ÝÜ›Ý]\×Ø[™Ù^XÝÜXÚÚ[™Ê
HÂˆ]]][]Y\ÈH
‹Ž
Bˆ›X\
[™^^[Ý]Ù[]J	™›Ü›X]JÛË[ØØ]YÚ[™^HŠK”T”ÓÓˆ‹˜[ÙJJBˆ˜ÛÛXÝŽ™XÏÏŠ
NÂˆ›Üˆ
[™^[]JH[ˆ[]Y\Ëš]\—Û]]

K™[[Y\˜]J
HÂˆ[]KšYH]ZYŽ™œ›ÛWÝLLŽ
[™^\ÈLLŽ
ÈJNÂˆBˆ][šÈHœ›ÛKËÛÛ›™XÝ[Û—ÚYˆ	œÝŸÝ\\ŽŽ“[šÈÂˆœ›ÛKˆËˆÛÛ›™XÝ[Û—ÚYˆÛÛ›™XÝ[Û—ÚYš[Ê
KˆX™[ˆÓÓ•PÕ‹š[Ê
Kˆ]NˆÝš[™ÎŽ›™]Ê
KˆÛÛ™šY[˜ÙNˆ‹ˆ\™XÝYˆYKˆ›Ý\ÎˆÝš[™ÎŽ›™]Ê
KˆÛÝ\˜ÙWÛ›Ý\ÎˆÝš[™ÎŽ›™]Ê
KˆÛÝ\˜ÙWÜ™Y™\™[˜ÙNˆÝš[™ÎŽ›™]Ê
Kˆ[™Ù\ÝÜÛÝ\˜ÙNˆ›Û™Kˆ]šX]\Îˆ™XÎŽ›™]Ê
KˆNÂˆ]]]Ø\ÙHHÝ\\ŽŽ™[[×ØØ\ÙJ
NÂˆØ\ÙK™[]Y\ÈH[]Y\ÎÂˆØ\ÙK›[šÜÈH™XÈVÂˆ[šÊ]ZYŽ™œ›ÛWÝLLŽ
JK]ZYŽ™œ›ÛWÝLLŽ
ŠKœZ\‹XKY›ÜØ\™ŠKˆ[šÊ]ZYŽ™œ›ÛWÝLLŽ
ŠK]ZYŽ™œ›ÛWÝLLŽ
JKœZ\‹XK\™]™\œÙHŠKˆ[šÊ]ZYŽ™œ›ÛWÝLLŽ
ÊK]ZYŽ™œ›ÛWÝLLŽ

KœZ\‹X‹Y›ÜØ\™ŠKˆ[šÊ]ZYŽ™œ›ÛWÝLLŽ

K]ZYŽ™œ›ÛWÝLLŽ
ÊKœZ\‹X‹\™]™\œÙHŠKˆ[šÊ]ZYŽ™œ›ÛWÝLLŽ
JK]ZYŽ™œ›ÛWÝLLŽ
JKœÙ[ˆŠKˆ[šÊˆ]ZYŽ™œ›ÛWÝLLŽ
JKˆ]ZYŽ™œ›ÛWÝLLŽ
ŠKˆ˜ÛÚ[˜ÚY[XKY›ÜØ\™‹ˆ
Kˆ[šÊˆ]ZYŽ™œ›ÛWÝLLŽ
ŠKˆ]ZYŽ™œ›ÛWÝLLŽ
JKˆ˜ÛÚ[˜ÚY[XK\™]™\œÙH‹ˆ
Kˆ[šÊˆ]ZYŽ™œ›ÛWÝLLŽ
ÊKˆ]ZYŽ™œ›ÛWÝLLŽ

Kˆ˜ÛÚ[˜ÚY[X‹Y›ÜØ\™‹ˆ
Kˆ[šÊˆ]ZYŽ™œ›ÛWÝLLŽ

Kˆ]ZYŽ™œ›ÛWÝLLŽ
ÊKˆ˜ÛÚ[˜ÚY[X‹\™]™\œÙH‹ˆ
KˆNÂˆ]ÜÚ][ÛœÈHÝŽ˜ÛÛXÝ[ÛœÎŽ’\ÚX\Ž™œ›ÛJÂˆ
]ZYŽ™œ›ÛWÝLLŽ
JKYÝZNŽœÜÌŠÌŒÌŒ
JKˆ
]ZYŽ™œ›ÛWÝLLŽ
ŠKYÝZNŽœÜÌŠŒŒŒ
JKˆ
]ZYŽ™œ›ÛWÝLLŽ
ÊKYÝZNŽœÜÌŠÌŒÌŒ
JKˆ
]ZYŽ™œ›ÛWÝLLŽ

KYÝZNŽœÜÌŠŒŒŒ
JKˆ
]ZYŽ™œ›ÛWÝLLŽ
JKYÝZNŽœÜÌŠLŒLŒ
JKˆ
]ZYŽ™œ›ÛWÝLLŽ
ŠKYÝZNŽœÜÌŠLŒLŒ
JKˆ
]ZYŽ™œ›ÛWÝLLŽ
ÊKYÝZNŽœÜÌŠLŒLŒ
JKˆ
]ZYŽ™œ›ÛWÝLLŽ

KYÝZNŽœÜÌŠLŒLŒ
JKˆJNÂˆ][™\ÈHÝ\\ŽŽ›[š×Û[™WÛÙ™œÙ]Ê	˜Ø\ÙJNÂˆ]›Ý]WÛ[™\ÈHÝ\\ŽŽ™Ù[ÛY]šX×Û[š×Û[™WÛÙ™œÙ]Ê	˜Ø\ÙK	œÜÚ][ÛœË	›[™\ÊNÂˆ]›Ý]\ÈHØ\ÙBˆ›[šÜÂˆš]\Š
Bˆ™[[Y\˜]J
Bˆ›X\

[™^[šÊ_Âˆ]Ý\HÜÚ][ÛœÖÉ›[šË™œ›ÛWNÂˆ][™HÜÚ][ÛœÖÉ›[šË×NÂˆÝ\\ŽŽ˜ÛÛ›™XÝ[Û—ØÝ\™WÜÚ[ÊÝ\[™›Ý]WÛ[™\ÖÚ[™^K[šË™œ›ÛHOH[šËÊBˆJBˆ˜ÛÛXÝŽ™XÏÏŠ
NÂ‚ˆ›ÜˆšYÚ[ˆ‹œ›Ý]\Ë›[Š
HÂˆ›ÜˆY[ˆ‹œšYÚÂˆ\ÜÙ\Û™HJˆ›Ý]\ÖÛYK›Ý]\ÖÜšYÚKˆ˜ÛË[ØØ]Y[šÈ›Ý]\ÈÛYH[™ÜšYÚH]\Ý›ÝÝ™\›\‚ˆ
NÂˆBˆBˆ›Üˆ
[™^›Ý]JH[ˆ›Ý]\Ëš]\Š
K™[[Y\˜]J
HÂˆ\ÜÙ\Ù\HJˆÝ\\ŽŽ›™X\™\ÝÛ[š×Ú[™^Ø]ÜÜÚ][ÛŠˆ	˜Ø\ÙK›[šÜËˆ	œÜÚ][ÛœËˆ	œ›Ý]WÛ[™\Ëˆ›Ý]VÎKˆKŒˆKˆ
KˆÛÛYJ[™^
KˆœÚ[\ˆÛˆÛË[ØØ]Y›Ý]HÚ[™^HÙ[XÝÈ]™[][ÛœÚ\™XÛÜ™‚ˆ
NÂˆBˆB‚ˆÖÝ\ÝBˆ›ˆÛÜœ™XÝ™\Ü×Ùš^\™WØ\ÜÚYÛœ×Ù\Ý[˜ÝÛ[™\×Ý×Ü\˜[[Ü™XÛÜ™Ê
HÂˆ]Ø\ÙNˆØ\ÙQš[HBˆÙ\™WÚœÛÛŽŽ™œ›ÛWÜÝŠ[˜ÛYWÜÝˆJ‹‹‹Ùš^\™\ËØÚ\ØÛÜœ™XÝ™\ÜË˜Ø\ÙKšœÛÛˆŠJBˆ™^XÝ
˜ÚXÚÙYZ[ˆÚ\ÛÜœ™XÝ™\ÜÈš^\™H\ÈH˜[YØ\ÙHŠNÂˆ][™\ÈHÝ\\ŽŽ›[š×Û[™WÛÙ™œÙ]Ê	˜Ø\ÙJNÂˆ]š\œÝÛ[šÈH	˜Ø\ÙK›[šÜÖÌNÂˆ]\˜[[Ú[™XÙ\Îˆ™XÏÏˆHØ\ÙBˆ›[šÜÂˆš]\Š
Bˆ™[[Y\˜]J
Bˆ™š[\Š
Ë[šÊ_Âˆ
[šË™œ›ÛHOHš\œÝÛ[šË™œ›ÛH	‰ˆ[šËÈOHš\œÝÛ[šËÊBˆ
[šË™œ›ÛHOHš\œÝÛ[šËÈ	‰ˆ[šËÈOHš\œÝÛ[šË™œ›ÛJBˆJBˆ›X\

[™^Ê_[™^
Bˆ˜ÛÛXÝ

NÂˆ\ÜÙ\Jˆ\˜[[Ú[™XÙ\Ë›[Š
HHˆ™š^\™HÙY\È\˜[[[™™]™\œÙY™XÛÜ™È‚ˆ
NÂˆ]›ÜØ\™ÜÝ\HYÝZNŽœÜÌŠLŒLŒ
NÂˆ]›ÜØ\™Ù[™HYÝZNŽœÜÌŠÌŒŒŒ
NÂˆ]]]Ý\™\ÈH™XÎŽ›™]Ê
NÂˆ›Üˆ[™^[ˆ\˜[[Ú[™XÙ\ÈÂˆ][šÈH	˜Ø\ÙK›[šÜÖÚ[™^NÂˆ]\×Ü™]™\œÙYH[šË™œ›ÛHOHš\œÝÛ[šË™œ›ÛNÂˆ]
Ý\[™
HHYˆ\×Ü™]™\œÙYÂˆ
›ÜØ\™Ù[™›ÜØ\™ÜÝ\
BˆH[ÙHÂˆ
›ÜØ\™ÜÝ\›ÜØ\™Ù[™
BˆNÂˆ]]]Ú[ÈBˆÝ\\ŽŽ˜ÛÛ›™XÝ[Û—ØÝ\™WÜÚ[ÊÝ\[™[™\ÖÚ[™^K[šË™œ›ÛHOH[šËÊNÂˆYˆ\×Ü™]™\œÙYÂˆÚ[Ëœ™]™\œÙJ
NÂˆBˆÝ\™\Ëœ\Ú

[™^Ú[ÊJNÂˆBˆ›ÜˆšYÚ[ˆ‹˜Ý\™\Ë›[Š
HÂˆ›ÜˆY[ˆ‹œšYÚÂˆ]
YÚ[™^YØÝ\™JHH	˜Ý\™\ÖÛYNÂˆ]
šYÚÚ[™^šYÚØÝ\™JHH	˜Ý\™\ÖÜšYÚNÂˆ\ÜÙ\Ù\HJYØÝ\™K›[Š
KšYÚØÝ\™K›[Š
JNÂˆ]Ý™\›\ÈHYØÝ\™Bˆš]\Š
Bˆžš\
šYÚØÝ\™JBˆ˜[

YšYÚ
_Y™\Ý[˜ÙJ
œšYÚ
HHŒÌŽŽ‘TÒSÓŠNÂˆ\ÜÙ\Jˆ[Ý™\›\Ëˆ™š^\™H[šÈ[™XÙ\ÈÛYÚ[™^H[™ÜšYÚÚ[™^H™[™\ˆHØ[YH›Ý]H‚ˆ
NÂˆBˆB‚ˆ]]][]WÜÜÚ][ÛœÎˆÝŽ˜ÛÛXÝ[ÛœÎŽ’\ÚX\]ZYYÝZNŽ”ÜÌˆHØ\ÙBˆ™[]Y\Âˆš]\Š
Bˆ™[[Y\˜]J
Bˆ›X\

[™^[]J_
[]KšYYÝZNŽœÜÌŠMLŒH[™^\ÈŒÌˆ
ˆLŒMLŒ
JJBˆ˜ÛÛXÝ

NÂˆ[]WÜÜÚ][ÛœËš[œÙ\
š\œÝÛ[šË™œ›ÛKYÝZNŽœÜÌŠLŒLŒ
JNÂˆ[]WÜÜÚ][ÛœËš[œÙ\
š\œÝÛ[šËËYÝZNŽœÜÌŠÌŒŒŒ
JNÂˆ]›Ý]WÛ[™\ÈHÝ\\ŽŽ™Ù[ÛY]šX×Û[š×Û[™WÛÙ™œÙ]Ê	˜Ø\ÙK	™[]WÜÜÚ][ÛœË	›[™\ÊNÂˆ›Üˆ
[™^[šÊH[ˆØ\ÙK›[šÜËš]\Š
K™[[Y\˜]J
K™š[\Š
Ë[šÊ_Âˆ
[šË™œ›ÛHOHš\œÝÛ[šË™œ›ÛH	‰ˆ[šËÈOHš\œÝÛ[šËÊBˆ
[šË™œ›ÛHOHš\œÝÛ[šËÈ	‰ˆ[šËÈOHš\œÝÛ[šË™œ›ÛJBˆJHÂˆ]Ú[ÈHÝ\\ŽŽ˜ÛÛ›™XÝ[Û—ØÝ\™WÜÚ[Êˆ[]WÜÜÚ][ÛœÖÉ›[šË™œ›ÛWKˆ[]WÜÜÚ][ÛœÖÉ›[šË×Kˆ›Ý]WÛ[™\ÖÚ[™^Kˆ[šË™œ›ÛHOH[šËËˆ
NÂˆ]Ú[\ˆHÚ[ÖÜÚ[Ë›[Š
HÈ—NÂˆ\ÜÙ\Ù\HJˆÝ\\ŽŽ›™X\™\ÝÛ[š×Ú[™^Ø]ÜÜÚ][ÛŠˆ	˜Ø\ÙK›[šÜËˆ	™[]WÜÜÚ][ÛœËˆ	œ›Ý]WÛ[™\ËˆÚ[\‹ˆKŒˆŒ‹Œˆ
KˆÛÛYJ[™^
KˆœÚ[\ˆÛˆš^\™H[šÈÚ[™^HÙ[XÝÈ]È^XÝ™[][ÛœÚ\™XÛÜ™‚ˆ
NÂˆBˆB‚ˆÖÝ\ÝBˆ›ˆÚ\Ùš]ÚYÛ›Ü™\×ÛZ\ÜÚ[™×ÚY×Ø[™ØÛÛZ[œ×ÜÙ[XÝYÙ[]WØØ\™Ê
HÂˆ]]][]Y\ÈH™XÈVÂˆ^[Ý]Ù[]JH‹”T”ÓÓˆ‹˜[ÙJKˆ^[Ý]Ù[]Jˆ‹“Ô‘ÐS’VUSÓˆ‹˜[ÙJKˆ^[Ý]Ù[]JÈ‹“ÐÐUSÓˆ‹˜[ÙJKˆNÂˆ[]Y\ÖÌKšYH]ZYŽ™œ›ÛWÝLLŽ
JNÂˆ[]Y\ÖÌKžHŒÂˆ[]Y\ÖÌKžHHŒÂˆ[]Y\ÖÌWKšYH]ZYŽ™œ›ÛWÝLLŽ
ŠNÂˆ[]Y\ÖÌWKžHKŒÂˆ[]Y\ÖÌWKžHHŒÂˆ[]Y\ÖÌ—KšYH]ZYŽ™œ›ÛWÝLLŽ
ÊNÂˆ[]Y\ÖÌ—KžHNÂˆ[]Y\ÖÌ—KžHHKŒÂˆ]Ø\ÙHHØ\ÙQš[HÂˆ›Ü›X]Ý™\œÚ[ÛŽˆNKˆ]Nˆ™š^\™H‹š[Ê
Kˆ\ØÜš\[ÛŽˆÝš[™ÎŽ›™]Ê
Kˆ[]Y\Ëˆ[šÜÎˆ™XÎŽ›™]Ê
KˆX™[Îˆ™XÎŽ›™]Ê
KˆXÝ]™WØÚ\ÚYˆ]ZYŽ™œ›ÛWÝLLŽ
ŠKˆXÝ]™WØÚ\Ý]Nˆ™š^\™H‹š[Ê
KˆXÝ]™WØÚ\Þ›ÛÛNˆKŒˆXÝ]™WØÚ\Ü[ŽˆÌŒŒKˆÚ\ØÛÛÜ™[˜]WØ›Ý[™Îˆ›Û™KˆÚ\ÝXœÎˆ™XÎŽ›™]Ê
KˆÚ\Ý[\]\Îˆ™XÎŽ›™]Ê
KˆXÝ]™WØÚ\Ý[\]Nˆ›Û™KˆÛ˜\ÚÝÎˆ™XÎŽ›™]Ê
Kˆ]]ÛX][Û—Ú›ØœÎˆ™XÎŽ›™]Ê
Kˆ]]ÛX][Û—Ü[œÎˆ™XÎŽ›™]Ê
Kˆ]]ÛX][Û—Ø˜]Ú\Îˆ™XÎŽ›™]Ê
Kˆ[\ÜÜÜXÚYšXØ][ÛœÎˆ™XÎŽ›™]Ê
KˆÜ˜\[ÜÛÝ\˜ÙWØØ][ÙÜÎˆ™XÎŽ›™]Ê
KˆØ]™YÜ]Îˆ™XÎŽ›™]Ê
KˆÙ[XÝ[Û—ÜÙ]Îˆ™XÎŽ›™]Ê
KˆØ]™YÜÜ[ÜÙX\˜Ú\Îˆ™XÎŽ›™]Ê
KˆNÂˆ\ÜÙ\JÝ\\ŽŽ˜Ú\Ùš]Ý˜[œÙ›Ü›J	˜Ø\ÙK	–×KYÝZNŽ”™XÝŽ““ÕS‘ÊKš\×Û›Û™J
JNÂˆ›ÜˆÚ^™H[ˆÙYÝZNŽ™XÌŠLŒÌŒ
KYÝZNŽ™XÌŠMŒŒŒŒ
WHÂˆ]™XÝHYÝZNŽ”™XÝŽ™œ›ÛWÛZ[—ÜÚ^™JYÝZNŽœÜÌŠÍËŒLKŒ
KÚ^™JNÂˆ]™\Ý[HÝ\\ŽŽ˜Ú\Ùš]Ý˜[œÙ›Ü›Jˆ	˜Ø\ÙKˆ	–Âˆ]ZYŽ™œ›ÛWÝLLŽ
NJKˆ]ZYŽ™œ›ÛWÝLLŽ
JKˆ]ZYŽ™œ›ÛWÝLLŽ
ŠKˆ]ZYŽ™œ›ÛWÝLLŽ
ÊKˆKˆ™XÝˆ
Bˆ™^XÝ
˜[YÙ[XÝY[]Y\È^\ÝŠNÂˆ\ÜÙ\J™\Ý[Œš\×Ùš[š]J
H	‰ˆ
ŒK‹LËŒ
K˜ÛÛZ[œÊ	œ™\Ý[Œ
JNÂˆ\ÜÙ\J™\Ý[ŒKžš\×Ùš[š]J
H	‰ˆ™\Ý[ŒKžKš\×Ùš[š]J
JNÂ‚ˆ]˜[œÙ›Ü›HHÝ\\ŽŽÚ\˜[œÙ›Ü›NŽ›™]Ê™XÝ™\Ý[Œ™\Ý[ŒJNÂˆ›Üˆ[]H[ˆ	˜Ø\ÙK™[]Y\ÈÂˆ]Ù[\ˆH˜[œÙ›Ü›K››Ü›X[^™YÝ×ÜØÜ™Y[Š[]Kž[]KžJNÂˆ\ÜÙ\Jˆ™XÝ˜ÛÛZ[œ×Ü™XÝ
Ý\\ŽŽ˜Ú\Ù[]WØØ\™Ø›Ý[™ÊÙ[\‹™\Ý[Œ
JKˆ™š]YØ\™›ÜˆßH]\ÝÝ^H[œÚYHHÚ\šY]ÜÜ]ÜÚ^™NßH‹ˆ[]K›˜[YBˆ
NÂˆBˆBˆB‚ˆÖÝ\ÝBˆ›ˆY˜][Ø[™Ý[™œ˜[YYÜØ]™YØÚ\ÝšY]Ü×Ü™\]Y\ÝÙš]Ø[ÛÛ—ÛÜ[Š
HÂˆ]]]Ø\ÙHHÝ\\ŽŽ™[[×ØØ\ÙJ
NÂˆ\ÜÙ\JÝ\\ŽŽ˜Ú\ÝšY]×Û™YY×Ú[š]X[Ùš]
	˜Ø\ÙJJNÂˆØ\ÙK˜XÝ]™WØÚ\Ü[ˆHÌL‹ŒMŒNÂˆ\ÜÙ\J\Ý\\ŽŽ˜Ú\ÝšY]×Û™YY×Ú[š]X[Ùš]
	˜Ø\ÙJJNÂˆØ\ÙK˜XÝ]™WØÚ\Ü[ˆHÌŒŒNÂˆØ\ÙK˜XÝ]™WØÚ\Þ›ÛÛHHKNÂˆ\ÜÙ\J\Ý\\ŽŽ˜Ú\ÝšY]×Û™YY×Ú[š]X[Ùš]
	˜Ø\ÙJJNÂˆØ\ÙK˜XÝ]™WØÚ\Þ›ÛÛHHKŒÂˆØ\ÙK˜Ú\ØÛÛÜ™[˜]WØ›Ý[™ÈHÛÛYJÌŒŒKŒKŒJNÂˆ\ÜÙ\J\Ý\\ŽŽ˜Ú\ÝšY]×Û™YY×Ú[š]X[Ùš]
	˜Ø\ÙJJNÂˆB‚ˆÖÝ\ÝBˆ›ˆ[›ÛX[Ý\×ØÚ\ØÛÛÜ™[˜]\×ÛX\ØÛÛœÚ\Ý[WÙ›Ü—Ùš]ÜÙ[XÝ[Û—Ü›Ý]\×Ø[™ÜXÚÙ]

HÂˆ]]]Ø\ÙHHÝ\\ŽŽ™[[×ØØ\ÙJ
NÂˆØ\ÙK™[]Y\ÈH™XÈVÂˆ^[Ý]Ù[]JH‹”T”ÓÓˆ‹˜[ÙJKˆ^[Ý]Ù[]Jˆ‹”T”ÓÓˆ‹˜[ÙJKˆ^[Ý]Ù[]JÈ‹”T”ÓÓˆ‹˜[ÙJKˆNÂˆØ\ÙK™[]Y\ÖÌKšYH]ZYŽ™œ›ÛWÝLLŽ
LJNÂˆØ\ÙK™[]Y\ÖÌKžHLLÌŒÂˆØ\ÙK™[]Y\ÖÌKžHHNŒÂˆØ\ÙK™[]Y\ÖÌWKšYH]ZYŽ™œ›ÛWÝLLŽ
LŠNÂˆØ\ÙK™[]Y\ÖÌWKžHKŒÂˆØ\ÙK™[]Y\ÖÌWKžHHMŒÂˆØ\ÙK™[]Y\ÖÌ—KšYH]ZYŽ™œ›ÛWÝLLŽ
LÊNÂˆØ\ÙK™[]Y\ÖÌ—KžHLÌŒÂˆØ\ÙK™[]Y\ÖÌ—KžHHËŒÂˆØ\ÙK›[šÜË[˜Ø]JJNÂˆØ\ÙK›[šÜÖÌK™œ›ÛHHØ\ÙK™[]Y\ÖÌKšYÂˆØ\ÙK›[šÜÖÌKÈHØ\ÙK™[]Y\ÖÌWKšYÂˆØ\ÙK›X™[Ë˜ÛX\Š
NÂˆ]™XÝHYÝZNŽ”™XÝŽ™œ›ÛWÛZ[—ÜÚ^™JYÝZNŽœÜÌŠŒËŒMËŒ
KYÝZNŽ™XÌŠLŒŒŒ
JNÂˆ]X\HÝ\\ŽŽÚ\ÛÛÜ™[˜]SX\Ž™›Ü—ØØ\ÙJ	˜Ø\ÙJNÂˆ]š]HÝ\\ŽŽ˜Ú\Ùš]Ý˜[œÙ›Ü›Jˆ	˜Ø\ÙKˆ	˜Ø\ÙK™[]Y\Ëš]\Š
K›X\
_KšY
K˜ÛÛXÝŽ™XÏÏŠ
Kˆ™XÝˆ
Bˆ[Ü˜\

NÂˆ]˜[œÙ›Ü›HHÝ\\ŽŽÚ\˜[œÙ›Ü›NŽÚ]ØÛÛÜ™[˜]\Ê™XÝš]Œš]ŒKX\
NÂˆ]Ù[ÛY]žHHÝ\\ŽŽ˜Ú\Ý™XÝÜ—ÙÙ[ÛY]žJ	˜Ø\ÙK™XÝš]Œš]ŒJNÂˆ]]]Ù[\œÎˆ™XÏÏˆHØ\ÙBˆ™[]Y\Âˆš]\Š
Bˆ›X\
_Ù[ÛY]žK™[]WÜÜÚ][ÛœÖÉ™KšYJBˆ˜ÛÛXÝ

NÂˆÙ[\œËœÛÜØžJKŸKžÝ[ØÛ\
	˜‹ž
K[ŠKžKÝ[ØÛ\
	˜‹žJJJNÂˆ\ÜÙ\JˆÙ[\œÂˆÚ[™ÝÜÊŠBˆ˜[
Z\ŸZ\–ÌK™\Ý[˜ÙJZ\–ÌWJHˆKŒ
Kˆ™\Ý[˜Ý^™[YHÜÚ][ÛœÈ]\Ý›ÝÛÛ\ÙH‚ˆ
NÂˆ›Üˆ[]H[ˆ	˜Ø\ÙK™[]Y\ÈÂˆ]Ù[\ˆH˜[œÙ›Ü›K››Ü›X[^™YÝ×ÜØÜ™Y[Š[]Kž[]KžJNÂˆ\ÜÙ\JÙ[\‹žš\×Ùš[š]J
H	‰ˆÙ[\‹žKš\×Ùš[š]J
JNÂˆ\ÜÙ\Ù\HJˆÝ\\ŽŽ˜Ú\Ù[]WØ]ÜÜÚ][ÛŠˆ	˜Ø\ÙK™[]Y\Ëˆ	™Ù[ÛY]žK™[]WÜÜÚ][ÛœËˆÙ[\‹ˆš]Œˆ
KˆÛÛYJ[]KšY
Bˆ
NÂˆ]™XÛÝ™\™YH˜[œÙ›Ü›KœØÜ™Y[—Ý×Û›Ü›X[^™Y
Ù[\ŠK[Ü˜\

NÂˆ\ÜÙ\J
™XÛÝ™\™YžH[]Kž
K˜XœÊ
HŒH	‰ˆ
™XÛÝ™\™YžHH[]KžJK˜XœÊ
HŒJNÂˆBˆ][šÈH	˜Ø\ÙK›[šÜÖÌNÂˆ]œ›ÛHHÙ[ÛY]žK™[]WÜÜÚ][ÛœÖÉ›[šË™œ›ÛWNÂˆ]ÈHÙ[ÛY]žK™[]WÜÜÚ][ÛœÖÉ›[šË×NÂˆ]Ý\™HBˆÝ\\ŽŽ˜ÛÛ›™XÝ[Û—ØÝ\™WÜÚ[Êœ›ÛKËÙ[ÛY]žKœ›Ý]WÛ[™\ÖÌH
ˆš]Œ˜[ÙJNÂˆ]Ú[\ˆHÝ\™VØÝ\™K›[Š
HÈ—NÂˆ\ÜÙ\JˆÝ\\ŽŽœÛ[[™WÙ\Ý[˜ÙJˆÚ[\‹ˆ	œÝ\\ŽŽ˜ÛÛ›™XÝ[Û—ØÝ\™WÜÚ[Êœ›ÛKËÙ[ÛY]žKœ›Ý]WÛ[™\ÖÌH
ˆš]Œ˜[ÙJBˆ
HŒBˆ
NÂˆ\ÜÙ\Ù\HJˆÝ\\ŽŽ›™X\™\ÝÛ[š×Ú[™^Ø]ÜÜÚ][ÛŠˆ	˜Ø\ÙK›[šÜËˆ	™Ù[ÛY]žK™[]WÜÜÚ][ÛœËˆ	™Ù[ÛY]žKœ›Ý]WÛ[™\ËˆÚ[\‹ˆš]ŒˆŒ‹Œˆ
KˆÛÛYJ
Bˆ
NÂˆ]Ý™ÈBˆÝ\\ŽŽ˜[˜[\Ú\×ÜXÚÙ]ÜÝ™Ê	˜Ø\ÙKÝ\\ŽŽ[˜[\Ú\ÔXÚÙ]\ØÛÜÝ\™NŽ™Y˜][

JK[Ü˜\

NÂˆ\ÜÙ\Ù\HJÝ™Ë›X]Ú\ÊÈ]KY[]OHŠK˜ÛÝ[

KØ\ÙK™[]Y\Ë›[Š
JNÂˆ\ÜÙ\Ù\HJÝ™Ë›X]Ú\ÊÈ]K\™XÛÜ™HŠK˜ÛÝ[

KØ\ÙK›[šÜË›[Š
JNÂˆ\ÜÙ\JˆÝ™Ë˜ÛÛZ[œÊ˜ÞWŒML‹ŒˆŠKˆ”Õ‘È\Ù\ÈHØ[YH›Ý[™YY™š[™HX\[™Ë›Ý\‹[›ÙHÛ[\[™È‚ˆ
NÂ‚ˆ]]]›Ü›X[HØ\ÙK˜ÛÛ™J
NÂˆ›Üˆ
[]K
JJH[‚ˆ›Ü›X[ˆ™[]Y\Âˆš]\—Û]]

Bˆžš\
ÊŒŒ
K
KŒKŒ
K
KŒJWJBˆÂˆ[]KžHÂˆ[]KžHHNÂˆBˆ\ÜÙ\JˆÝ\\ŽŽÚ\ÛÛÜ™[˜]SX\Ž™›Ü—ØØ\ÙJ	››Ü›X[
KšY[]Kˆ›Ü™[˜\žH›Ü›X[^™YÚ\È™]Z[ˆY[]HX\[™È‚ˆ
NÂ‚ˆ]]]^™[Y\ÈH›Ü›X[˜ÛÛ™J
NÂˆ^™[Y\Ë™[]Y\ÖÌKžHYŒÌŽŽ“PVÂˆ^™[Y\Ë™[]Y\ÖÌWKžHŒÌŽŽ“PVÂˆ^™[Y\Ë™[]Y\ÖÌ—KžHHŒÌŽŽ“SŽÂˆ]^™[YWÛX\HÝ\\ŽŽÚ\ÛÛÜ™[˜]SX\Ž™›Ü—ØØ\ÙJ	™^™[Y\ÊNÂˆ\ÜÙ\J^™[YWÛX\×ÝšY]ÜÜ
YŒÌŽŽ“PVŒ
Kžš\×Ùš[š]J
JNÂˆ\ÜÙ\J^™[YWÛX\×ÝšY]ÜÜ
ŒÌŽŽ“PVŒ
Kžš\×Ùš[š]J
JNÂˆ\ÜÙ\Ù\HJˆ^™[YWÛX\×ÝšY]ÜÜ
ŒÌŽŽ“S‹ŒÌŽŽ’S‘’S’UJKˆYÝZNŽœÜÌŠKJBˆ
NÂˆ]Ý™ÈHÝ\\ŽŽ˜[˜[\Ú\×ÜXÚÙ]ÜÝ™Ê	™^™[Y\ËÝ\\ŽŽ[˜[\Ú\ÔXÚÙ]\ØÛÜÝ\™NŽ™Y˜][

JBˆ[Ü˜\

NÂˆ\ÜÙ\J\Ý™Ë˜ÛÛZ[œÊ“˜SˆŠH	‰ˆ\Ý™Ë˜ÛÛZ[œÊš[™ˆŠJNÂˆB‚ˆÖÝ\ÝBˆ›ˆÝ[™[Û™WØÚ\ÛX™[×Ù×Û›ÝØÚ[™ÙWÙ[]WØÛÛÜ™[˜]WÛX\[™Ê
HÂˆ]]]Ø\ÙHHÝ\\ŽŽ™[[×ØØ\ÙJ
NÂˆØ\ÙK™[]Y\Ë[˜Ø]JŠNÂˆØ\ÙK™[]Y\ÖÌKžHLKŒÂˆØ\ÙK™[]Y\ÖÌKžHHL‹ŒÂˆØ\ÙK™[]Y\ÖÌWKžHŒÂˆØ\ÙK™[]Y\ÖÌWKžHHNKŒÂˆØ\ÙK›X™[Ëœ\Ú
Ý\\ŽŽÚ\X™[ÂˆYˆ]ZYŽ™œ›ÛWÝLLŽ
NNJKˆ^ˆ“Ý]\ˆ[››Ý][Ûˆ‹š[Ê
KˆˆKˆNˆKˆ›ÛÜÚ^™NˆM‹ŒˆÛÛÜŽˆÌKˆ\×ÛYÙ[™ˆ˜[ÙKˆYÙ[™Ù[šY\Îˆ™XÎŽ›™]Ê
KˆYÙ[™Ù[šY\×Ý[˜Ø]Yˆ˜[ÙKˆ[\]WÜ[\×Ù›ÜŽˆ›Û™KˆJNÂˆ]™Y›Ü™HHÝ\\ŽŽÚ\ÛÛÜ™[˜]SX\Ž™›Ü—ØØ\ÙJ	˜Ø\ÙJNÂˆ][]WØ™Y›Ü™HH™Y›Ü™K×ÝšY]ÜÜ
Ø\ÙK™[]Y\ÖÌKžØ\ÙK™[]Y\ÖÌKžJNÂˆØ\ÙK›X™[ÖÌKžHWÌÌŒÂˆØ\ÙK›X™[ÖÌKžHHLWÌÌŒÂˆ]Y\ˆHÝ\\ŽŽÚ\ÛÛÜ™[˜]SX\Ž™›Ü—ØØ\ÙJ	˜Ø\ÙJNÂˆ\ÜÙ\Ù\HJY\‹›Z[‹™Y›Ü™K›Z[ŠNÂˆ\ÜÙ\Ù\HJY\‹›X^™Y›Ü™K›X^
NÂˆ\ÜÙ\Ù\HJˆY\‹×ÝšY]ÜÜ
Ø\ÙK™[]Y\ÖÌKžØ\ÙK™[]Y\ÖÌKžJKˆ[]WØ™Y›Ü™Bˆ
NÂˆB‚ˆÖÝ\ÝBˆ›ˆ™X˜\ÙWØÚ\ØÛÛÜ™[˜]\×Ü™\Ù\™\×ÝWÙ\Ü^YYÛ^[Ý]Ø[™Û›Ü›X[^™\×ÛX™[Ê
HÂˆ]]]Ø\ÙHHÝ\\ŽŽ™[[×ØØ\ÙJ
NÂˆØ\ÙK™[]Y\Ë[˜Ø]JÊNÂˆ›Üˆ
[]K
JJH[‚ˆØ\ÙK™[]Y\Âˆš]\—Û]]

Bˆžš\
ÊŒL‹ŒMJK
ÎJK
ŽKMÍJWJBˆÂˆ[]KžHÂˆ[]KžHHNÂˆBˆØ\ÙK›X™[Ëœ\Ú
Ý\\ŽŽÚ\X™[ÂˆYˆ]ZYŽ™œ›ÛWÝLLŽ
NNJKˆ^ˆ”™Y™\™[˜ÙH[››Ý][Ûˆ‹š[Ê
KˆˆŒ‹ˆNˆLLŒˆ›ÛÜÚ^™NˆM‹ŒˆÛÛÜŽˆÌKˆ\×ÛYÙ[™ˆ˜[ÙKˆYÙ[™Ù[šY\Îˆ™XÎŽ›™]Ê
KˆYÙ[™Ù[šY\×Ý[˜Ø]Yˆ˜[ÙKˆ[\]WÜ[\×Ù›ÜŽˆ›Û™KˆJNÂˆ]™XÝHYÝZNŽ”™XÝŽ™œ›ÛWÛZ[—ÜÚ^™JYÝZNŽœÜÌŠŒËŒMËŒ
KYÝZNŽ™XÌŠLŒÌŒ
JNÂˆ]›ÛÛHHKŒÍNÂˆ][ˆHYÝZNŽ™XÌŠMŒLŒ‹Œ
NÂˆ]™Y›Ü™WÛX\HÝ\\ŽŽÚ\ÛÛÜ™[˜]SX\Ž™›Ü—ØØ\ÙJ	˜Ø\ÙJNÂˆ]™Y›Ü™WÝ˜[œÙ›Ü›HHÝ\\ŽŽÚ\˜[œÙ›Ü›NŽÚ]ØÛÛÜ™[˜]\Ê™XÝ›ÛÛK[‹™Y›Ü™WÛX\
NÂˆ]™Y›Ü™WÙ[]Y\Îˆ™XÏÏˆHØ\ÙBˆ™[]Y\Âˆš]\Š
Bˆ›X\
[]_™Y›Ü™WÝ˜[œÙ›Ü›K››Ü›X[^™YÝ×ÜØÜ™Y[Š[]Kž[]KžJJBˆ˜ÛÛXÝ

NÂˆ]™Y›Ü™WÛX™[Îˆ™XÏÏˆHØ\ÙBˆ›X™[Âˆš]\Š
Bˆ›X\
X™[™Y›Ü™WÝ˜[œÙ›Ü›K››Ü›X[^™YÝ×ÜØÜ™Y[ŠX™[žX™[žJJBˆ˜ÛÛXÝ

NÂ‚ˆ\ÜÙ\Ù\HJˆÝ\\ŽŽœ™X˜\ÙWØØ\ÙWØÚ\ØÛÛÜ™[˜]\Ê	›]]Ø\ÙJKˆÛÛYJ
‹ËJJBˆ
NÂˆ]Y\—ÛX\HÝ\\ŽŽÚ\ÛÛÜ™[˜]SX\Ž™›Ü—ØØ\ÙJ	˜Ø\ÙJNÂˆ\ÜÙ\JY\—ÛX\šY[]JNÂˆ\ÜÙ\JˆØ\ÙK™[]Y\Ëš]\Š
K˜[
[]_Âˆ
Œ‹LKŒ
K˜ÛÛZ[œÊ	™[]Kž
H	‰ˆ
Œ‹LKŒ
K˜ÛÛZ[œÊ	™[]KžJBˆJBˆ
NÂˆ\ÜÙ\JˆØ\ÙK›X™[Âˆš]\Š
Bˆ˜[
X™[È
Œ‹LKŒ
K˜ÛÛZ[œÊ	›X™[ž
H	‰ˆ
Œ‹LKŒ
K˜ÛÛZ[œÊ	›X™[žJHJBˆ
NÂˆ]Y\—Ý˜[œÙ›Ü›HHÝ\\ŽŽÚ\˜[œÙ›Ü›NŽÚ]ØÛÛÜ™[˜]\Ê™XÝ›ÛÛK[‹Y\—ÛX\
NÂˆ›Üˆ
[]K^XÝY
H[ˆØ\ÙK™[]Y\Ëš]\Š
Kžš\
™Y›Ü™WÙ[]Y\ÊHÂˆ\ÜÙ\JˆY\—Ý˜[œÙ›Ü›Bˆ››Ü›X[^™YÝ×ÜØÜ™Y[Š[]Kž[]KžJBˆ™\Ý[˜ÙJ^XÝY
BˆŒBˆ
NÂˆBˆ›Üˆ
X™[^XÝY
H[ˆØ\ÙK›X™[Ëš]\Š
Kžš\
™Y›Ü™WÛX™[ÊHÂˆ\ÜÙ\JˆY\—Ý˜[œÙ›Ü›Bˆ››Ü›X[^™YÝ×ÜØÜ™Y[ŠX™[žX™[žJBˆ™\Ý[˜ÙJ^XÝY
BˆŒBˆ
NÂˆBˆ\ÜÙ\Ù\HJÝ\\ŽŽœ™X˜\ÙWØØ\ÙWØÚ\ØÛÛÜ™[˜]\Ê	›]]Ø\ÙJK›Û™JNÂ‚ˆ]]]Ý[WÚY[]WØ›Ý[™ÈHØ\ÙK˜ÛÛ™J
NÂˆÝ[WÚY[]WØ›Ý[™Ë™[]Y\ÖÌKžHHKŒNÂˆÝ[WÚY[]WØ›Ý[™Ë™[]Y\ÖÌ—KžHHMÍNÂˆÝ[WÚY[]WØ›Ý[™Ë›X™[ÖÌKžHLÌŒÂˆÝ[WÚY[]WØ›Ý[™Ë›X™[ÖÌKžHHLLÌŒÂˆÝ[WÚY[]WØ›Ý[™Ë˜Ú\ØÛÛÜ™[˜]WØ›Ý[™ÈHÛÛYJÌŒŒKŒKŒJNÂˆ\ÜÙ\Ù\HJˆÝ\\ŽŽœ™X˜\ÙWØØ\ÙWØÚ\ØÛÛÜ™[˜]\Ê	›]]Ý[WÚY[]WØ›Ý[™ÊKˆÛÛYJ
‹ËJJBˆ
NÂˆ\ÜÙ\JˆÝ[WÚY[]WØ›Ý[™Ë™[]Y\Ëš]\Š
K˜[
[]_Âˆ
Œ‹LKŒ
K˜ÛÛZ[œÊ	™[]Kž
H	‰ˆ
Œ‹LKŒ
K˜ÛÛZ[œÊ	™[]KžJBˆJBˆ
NÂˆ\ÜÙ\JˆÝ[WÚY[]WØ›Ý[™Âˆ›X™[Âˆš]\Š
Bˆ˜[
X™[È
Œ‹LKŒ
K˜ÛÛZ[œÊ	›X™[ž
H	‰ˆ
Œ‹LKŒ
K˜ÛÛZ[œÊ	›X™[žJHJBˆ
NÂˆB‚ˆÖÝ\ÝBˆ›ˆXY\Ü×ÝšY]×ÛY[WÛÙ™™\œ×Û›Ü›X[^˜][Û—Ù›Ü—ÛÝ]ÛÙ—Ü˜[™ÙWØÚ\ØÛÛÜ™[˜]\Ê
HÂˆ]]]Ø\ÙNˆØ\ÙQš[HBˆÙ\™WÚœÛÛŽŽ™œ›ÛWÜÝŠ[˜ÛYWÜÝˆJ‹‹‹Ùš^\™\ËØÚ\ØÛÜœ™XÝ™\ÜË˜Ø\ÙKšœÛÛˆŠJBˆ™^XÝ
˜ÚXÚÙYZ[ˆÚ\š^\™H\È˜[YŠNÂˆØ\ÙK™[]Y\ÖÌKžHHNÂˆ]]]\H\Ž˜]]ÛX][Û—ØÛÛ^
Ø\ÙK‹Ý\ÚXY\ÜË[›Ü›X[^™KXÚ\˜Ø\ÙKšœÛÛˆŠNÂˆ]ÛÛ^HYÝZNŽÛÛ^Ž™Y˜][

NÂˆ]]]œ˜[YHHYœ˜[YNŽ‘œ˜[YNŽ—Û™]×ÚÚ]\Ý

NÂˆ]]][YHHŒÂˆ™[™\—ÚXY\Ü×Ø\Ùœ˜[YJ	˜ÛÛ^	›]]\	›]]œ˜[YK[YK™XÎŽ›™]Ê
JNÂˆÛXÚ×ÚXY\Ü×Ý^
	˜ÛÛ^	›]]\	›]]œ˜[YK	›]][YK•šY]ø )ˆŠNÂˆ]Y[HH™[™\—ÚXY\Ü×Ø\Ùœ˜[YJ	˜ÛÛ^	›]]\	›]]œ˜[YK[YK™XÎŽ›™]Ê
JNÂˆ]XÝ[ÛˆH“›Ü›X[^™HÚ\ÛÛÜ™[˜]\È0­ÈHÝ]Ùˆ˜[™ÙHŽÂˆ\ÜÙ\Jš[™ÚXY\Ü×Ý^ÜÚ[
	›Y[KXÝ[ÛŠKš\×ÜÛÛYJ
JNÂˆÛXÚ×ÚXY\Ü×Ýš\ÚX›WÝ^
	˜ÛÛ^	›]]\	›]]œ˜[YK	›]][YK	›Y[KXÝ[ÛŠNÂˆ\ÜÙ\J\˜Ø\ÙK˜Ú\ØÛÛÜ™[˜]WØ›Ý[™Ëš\×ÜÛÛYJ
JNÂˆ\ÜÙ\Jˆ\˜Ø\ÙK™[]Y\Ëš]\Š
K˜[
[]_Âˆ
Œ‹LKŒ
K˜ÛÛZ[œÊ	™[]Kž
H	‰ˆ
Œ‹LKŒ
K˜ÛÛZ[œÊ	™[]KžJBˆJBˆ
NÂˆ\ÜÙ\J\œÝ]\Ë˜ÛÛZ[œÊ”ÐU‘HÐTÑHÈÑQTŠJNÂˆB‚ˆÖÝ\ÝBˆ›ˆ[›ÛX[Ý\×Ù[]WÙ˜Y×ÚÙY\×ÙÜ˜\ÙÙ[ÛY]žWÛÛ—ÝWÙœ›Þ™[—ØÛÛÜ™[˜]WÛX\

HÂˆ]]]Ø\ÙHHÝ\\ŽŽ™[[×ØØ\ÙJ
NÂˆØ\ÙK™[]Y\Ë[˜Ø]JŠNÂˆØ\ÙK™[]Y\ÖÌKšYH]ZYŽ™œ›ÛWÝLLŽ
ŒJNÂˆØ\ÙK™[]Y\ÖÌKžHLLŒÂˆØ\ÙK™[]Y\ÖÌKžHHKŒÂˆØ\ÙK™[]Y\ÖÌWKšYH]ZYŽ™œ›ÛWÝLLŽ
ŒŠNÂˆØ\ÙK™[]Y\ÖÌWKžHŒŒÂˆØ\ÙK™[]Y\ÖÌWKžHHŒÂˆ]œ›Þ™[ˆHÝ\\ŽŽÚ\ÛÛÜ™[˜]SX\Ž™›Ü—ØØ\ÙJ	˜Ø\ÙJNÂˆØ\ÙK˜Ú\ØÛÛÜ™[˜]WØ›Ý[™ÈHÛÛYJœ›Þ™[‹˜›Ý[™Ê
JNÂˆØ\ÙK™[]Y\ÖÌKžHLLÌŒÂˆ]™XÝHYÝZNŽ”™XÝŽ™œ›ÛWÛZ[—ÜÚ^™JYÝZNŽ”ÜÌŽŽ–‘T“ËYÝZNŽ™XÌŠLŒŒŒ
JNÂˆ]Ù[ÛY]žHHÝ\\ŽŽ˜Ú\Ý™XÝÜ—ÙÙ[ÛY]žWÝÚ]ØÛÛÜ™[˜]\Êˆ	˜Ø\ÙKˆ™XÝˆKŒˆYÝZNŽ•™XÌŽŽ–‘T“Ëˆœ›Þ™[‹ˆ
NÂˆ]^XÝYHÝ\\ŽŽÚ\˜[œÙ›Ü›NŽÚ]ØÛÛÜ™[˜]\Ê™XÝKŒYÝZNŽ•™XÌŽŽ–‘T“Ëœ›Þ™[ŠBˆ››Ü›X[^™YÝ×ÜØÜ™Y[ŠØ\ÙK™[]Y\ÖÌKžØ\ÙK™[]Y\ÖÌKžJNÂˆ\ÜÙ\Ù\HJÙ[ÛY]žK™[]WÜÜÚ][ÛœÖÉ˜Ø\ÙK™[]Y\ÖÌKšYK^XÝY
NÂˆ]]™HHÝ\\ŽŽ˜Ú\Ý™XÝÜ—ÙÙ[ÛY]žWÝÚ]ØÛÛÜ™[˜]\Êˆ	˜Ø\ÙKˆ™XÝˆKŒˆYÝZNŽ•™XÌŽŽ–‘T“ËˆÝ\\ŽŽÚ\ÛÛÜ™[˜]SX\Ž™œ›ÛWÙ[]WÜÜÚ][ÛœÊ	˜Ø\ÙJKˆ
NÂˆ\ÜÙ\Û™HJˆÙ[ÛY]žK™[]WÜÜÚ][ÛœÖÉ˜Ø\ÙK™[]Y\ÖÌKšYKˆ]™K™[]WÜÜÚ][ÛœÖÉ˜Ø\ÙK™[]Y\ÖÌKšYBˆ
NÂˆ]™[ØYYˆÝ\\ŽŽØ\ÙQš[HHÙ\™WÚœÛÛŽŽ™œ›ÛWÜÝŠˆ	œÙ\™WÚœÛÛŽŽ×ÜÝš[™Ê	˜Ø\ÙJK™^XÝ
˜Ø\ÙHÚ]ÛÛÜ™[˜]H›Ý[™ÈÙ\šX[^™\ÈŠKˆ
Bˆ™^XÝ
œØ]™YÛÛÜ™[˜]H›Ý[™È\Ù\šX[^™HŠNÂˆ\ÜÙ\Ù\HJˆÝ\\ŽŽÚ\ÛÛÜ™[˜]SX\Ž™›Ü—ØØ\ÙJ	œ™[ØYY
K›Z[‹ˆœ›Þ™[‹›Z[‚ˆ
NÂˆ\ÜÙ\Ù\HJˆÝ\\ŽŽÚ\ÛÛÜ™[˜]SX\Ž™›Ü—ØØ\ÙJ	œ™[ØYY
K›X^ˆœ›Þ™[‹›X^ˆ
NÂˆB‚ˆÖÝ\ÝBˆ›ˆYÙ[™\˜]WØÚ\Ø^\×ÚÙY\ØWÜ™]™\œÚX›WÙ˜Y×Ü˜[™ÙJ
HÂˆ]™XÝHYÝZNŽ”™XÝŽ™œ›ÛWÛZ[—ÜÚ^™JYÝZNŽ”ÜÌŽŽ–‘T“ËYÝZNŽ™XÌŠLŒŒŒ
JNÂˆ›Üˆ
JH[ˆÊËŒLËŒ
K
ŒÌŽŽ“PVYŒÌŽŽ“PV
WHÂˆ]]]Ø\ÙHHÝ\\ŽŽ™[[×ØØ\ÙJ
NÂˆØ\ÙK™[]Y\Ë[˜Ø]JJNÂˆØ\ÙK™[]Y\ÖÌKžHÂˆØ\ÙK™[]Y\ÖÌKžHHNÂˆ]ÛÛÜ™[˜]\ÈHÝ\\ŽŽÚ\ÛÛÜ™[˜]SX\Ž™›Ü—ØØ\ÙJ	˜Ø\ÙJNÂˆ]˜[œÙ›Ü›HBˆÝ\\ŽŽÚ\˜[œÙ›Ü›NŽÚ]ØÛÛÜ™[˜]\Ê™XÝKŒYÝZNŽ•™XÌŽŽ–‘T“ËÛÛÜ™[˜]\ÊNÂˆ]Ù[\ˆH˜[œÙ›Ü›K››Ü›X[^™YÝ×ÜØÜ™Y[ŠJNÂˆ\ÜÙ\Ù\HJÙ[\‹™XÝ˜Ù[\Š
JNÂˆ]Ú[\ˆHYˆš\×ÜÚYÛ—ÜÜÚ]]™J
H	‰ˆˆKŒLÌÂˆÙ[\ˆ
ÈYÝZNŽ™XÌŠNŒŒ
BˆH[ÙHÂˆÙ[\ˆ
ÈYÝZNŽ™XÌŠŒMŒ
BˆNÂˆ][Ý™YH˜[œÙ›Ü›KœØÜ™Y[—Ý×Û›Ü›X[^™Y
Ú[\ŠK[Ü˜\

NÂˆ\ÜÙ\J[Ý™Yžš\×Ùš[š]J
H	‰ˆ[Ý™YžKš\×Ùš[š]J
JNÂˆ\ÜÙ\Û™HJ[Ý™Yž
NÂˆ\ÜÙ\Û™HJ[Ý™YžKJNÂˆ]›Ý[™Ýš\H˜[œÙ›Ü›K››Ü›X[^™YÝ×ÜØÜ™Y[Š[Ý™Yž[Ý™YžJNÂˆ\ÜÙ\J›Ý[™Ýš\™\Ý[˜ÙJÚ[\ŠHŒJNÂˆBˆB‚ˆÖÝ\ÝBˆ›ˆÚ\Ý[\]\×ÜØ]™WØ\WØ[™Ü™\XÙWØÛÛ™][Û˜[Ø]šX]WÜ[\Ê
HÂˆ]]]Ø\ÙHHÝ\\ŽŽ™[[×ØØ\ÙJ
NÂˆØ\ÙK˜XÝ]™WØÚ\Ý]HHÛÛ™][Û˜[[\È‹š[Ê
NÂˆØ\ÙK™[]Y\Ë˜ÛX\Š
NÂˆØ\ÙK›[šÜË˜ÛX\Š
NÂˆ][HHÝ\\ŽŽÚ\YÙ[™[žHÂˆ\ØÜš\[ÛŽˆXÝ]™Hš[Üš]HÛÛXÝÈ‹š[Ê
KˆÞ[X›ÛˆÝ\\ŽŽÚ\YÙ[™Þ[X›ÛŽ]šX]PÚ\˜ÛKˆÛÛÜŽˆÌŒŒKŒKˆ]šX]WØÛ\ÜÎˆÛÛYJ”Ý]\È‹š[Ê
JKˆÚÝ×ÛÛ—ØÚ\ˆYKˆÛÛ™][Û˜[ØÛÛÜŽˆYKˆX]ÚÙ^XÝÝ˜[YNˆ˜[ÙKˆÛÛ™][ÛŽˆÝ\\ŽŽÚ\YÙ[™ÛÛ™][ÛŽŽ‘\]X[ˆÛÛ™][Û˜[Ý˜[YNˆPÕU‘H‹š[Ê
KˆY][Û˜[ØÛÛ™][ÛœÎˆ™XÈVÜÝ\\ŽŽÚ\YÙ[™ÛÛ™][Û”[HÂˆ]šX]WØÛ\ÜÎˆ”š[Üš]H‹š[Ê
KˆÛÛ™][ÛŽˆÝ\\ŽŽÚ\YÙ[™ÛÛ™][ÛŽŽ‘Ü™X]\•[‹ˆ˜[YNˆH‹š[Ê
KˆWKˆY][Û˜[ØÛÛ™][Ûœ×ÛX]ÚØ[žNˆ˜[ÙKˆÛÛ™][Û—Ù^™\ÜÚ[ÛŽˆ›Û™KˆÛÛ™][Û˜[Û[™WÝÚYˆÛÛYJËJKˆNÂˆØ\ÙK›X™[Ëœ\Ú
Ý\\ŽŽÚ\X™[ÂˆYˆ]ZYŽ™œ›ÛWÝLLŽ
L
Kˆ^ˆÚ\YÙ[™‹š[Ê
KˆˆKˆNˆKˆ›ÛÜÚ^™NˆL‹ŒˆÛÛÜŽˆÌKˆ\×ÛYÙ[™ˆYKˆYÙ[™Ù[šY\Îˆ™XÈVÜ[K˜ÛÛ™J
WKˆYÙ[™Ù[šY\×Ý[˜Ø]Yˆ˜[ÙKˆ[\]WÜ[\×Ù›ÜŽˆ›Û™KˆJNÂ‚ˆ]]]\HÝ\\ŽŽ\Ž˜]]ÛX][Û—ØÛÛ^
Ø\ÙK‹Ý\ØÚ\][\]K\[\Ë˜Ø\ÙKšœÛÛˆŠNÂˆ\œØ]™WØÚ\Ý[\]J
NÂˆ][\]WÚYH\˜Ø\ÙK˜Ú\Ý[\]\ÖÌKšYÂˆ\ÜÙ\J\˜Ø\ÙK˜Ú\Ý[\]\ÖÌK˜ÛÛ™][Û˜[Ü[\ÈOHÜ[K˜ÛÛ™J
WJNÂˆ\ÜÙ\JX\˜Ø\ÙK˜Ú\Ý[\]\ÖÌK˜ÛÛ™][Û˜[Ü[\×Ý[˜Ø]Y
NÂˆ\ÜÙ\J\œÝ]\Ë˜ÛÛZ[œÊŒHÓÓ‘USÓS•STÈŠJNÂ‚ˆ]YØXÞWÝ[\]NˆÝ\\ŽŽÚ\[\]HHÙ\™WÚœÛÛŽŽ™œ›ÛWÝ˜[YJÙ\™WÚœÛÛŽŽšœÛÛˆJÂˆšYŽˆ]ZYŽ™œ›ÛWÝLLŽ
LJKˆ›˜[YHŽˆ“YØXÞH[\]H‹ˆ™[]WÜÝ[\ÈŽˆ×Kˆœ™[][ÛœÚ\Ý\\ÈŽˆ×BˆJJBˆ™^XÝ
›Û\ˆ[\]\ÈÚ]Ý]ÛÛ™][Û˜[[HšY[È™[XZ[ˆ™XYX›HŠNÂˆ\ÜÙ\JYØXÞWÝ[\]K˜ÛÛ™][Û˜[Ü[\Ëš\×Ù[\J
JNÂˆ\ÜÙ\J[YØXÞWÝ[\]K˜ÛÛ™][Û˜[Ü[\×Ý[˜Ø]Y
NÂˆ]YØXÞWÛX™[ˆÝ\\ŽŽÚ\X™[HÙ\™WÚœÛÛŽŽ™œ›ÛWÝ˜[YJÙ\™WÚœÛÛŽŽšœÛÛˆJÂˆšYŽˆ]ZYŽ™œ›ÛWÝLLŽ
LÊKˆ^Žˆ“YØXÞHYÙ[™‹ˆžŽˆKˆžHŽˆKˆ™›ÛÜÚ^™HŽˆL‹Œˆ˜ÛÛÜˆŽˆÌKˆš\×ÛYÙ[™ŽˆYKˆ›YÙ[™Ù[šY\ÈŽˆ×Kˆ›YÙ[™Ù[šY\×Ý[˜Ø]YŽˆ˜[ÙBˆJJBˆ™^XÝ
›Û\ˆÚ\X™[ÈÚ]Ý]Ù[™\˜]Y][\]HÝÛ™\œÚ\™[XZ[ˆ™XYX›HŠNÂˆ\ÜÙ\Ù\HJYØXÞWÛX™[[\]WÜ[\×Ù›Ü‹›Û™JNÂ‚ˆ]]][]HH^[Ý]Ù[]J[˜[\Ý\™Ù]‹”T”ÓÓˆ‹˜[ÙJNÂˆ[]K˜]šX]\ÈH™XÈVÂˆ
”Ý]\È‹š[Ê
KPÕU‘H‹š[Ê
JKˆ
”š[Üš]H‹š[Ê
KŽH‹š[Ê
JKˆNÂˆ\˜Ø\ÙK™[]Y\ÈH™XÈVÙ[]WNÂˆ]]]ØØ[Ü[HH[K˜ÛÛ™J
NÂˆØØ[Ü[K˜ÛÛÜˆHÌŒŒNÂˆØØ[Ü[K˜ÛÛ™][Û˜[Û[™WÝÚYHÛÛYJKŒ
NÂˆ\˜Ø\ÙK›X™[ÈH™XÈVÜÝ\\ŽŽÚ\X™[ÂˆYˆ]ZYŽ™œ›ÛWÝLLŽ
LŠKˆ^ˆ“ØØ[[\È‹š[Ê
KˆˆŒKˆNˆŒKˆ›ÛÜÚ^™NˆL‹ŒˆÛÛÜŽˆÌKˆ\×ÛYÙ[™ˆYKˆYÙ[™Ù[šY\Îˆ™XÈVÜ[K˜ÛÛ™J
KØØ[Ü[WKˆYÙ[™Ù[šY\×Ý[˜Ø]Yˆ˜[ÙKˆ[\]WÜ[\×Ù›ÜŽˆ›Û™KˆWNÂˆ\˜\WØÚ\Ý[\]J[\]WÚY
NÂ‚ˆ\ÜÙ\Ù\HJˆÝ\\ŽŽ˜Ú\ØÛÛ™][Û˜[Ø]šX]WØÛÛÜŠˆ	˜\˜Ø\ÙK™[]Y\ÖÌK˜]šX]\Ëˆ	˜\˜Ø\ÙK›X™[Âˆ
KˆÛÛYJÌŒŒKŒJKˆ[\]H[\ÈZÙH™XÙY[˜ÙHÝ™\ˆÛÛ™›XÝ[™ÈÚ\[\È‚ˆ
NÂˆ\ÜÙ\Ù\HJˆÝ\\ŽŽ˜Ú\ØÛÛ™][Û˜[Ø]šX]WÛ[™WÝÚY
ˆ	˜\˜Ø\ÙK™[]Y\ÖÌK˜]šX]\Ëˆ	˜\˜Ø\ÙK›X™[Âˆ
KˆÛÛYJËJBˆ
NÂˆ\ÜÙ\Ù\HJˆ\˜Ø\ÙBˆ›X™[Âˆš]\Š
Bˆ™š[\ŠX™[X™[[\]WÜ[\×Ù›ÜˆOHÛÛYJ[\]WÚY
JBˆ˜ÛÝ[

KˆBˆ
NÂ‚ˆ]Ø]™YØØ\ÙHHÙ\™WÚœÛÛŽŽ×ÜÝš[™Ê	˜\˜Ø\ÙJK™^XÝ
˜Ø\ÙHÙ\šX[^˜][ÛˆÝXØÙYYÈŠNÂˆ]™\ÝÜ™YØØ\ÙNˆÝ\\ŽŽØ\ÙQš[HBˆÙ\™WÚœÛÛŽŽ™œ›ÛWÜÝŠ	œØ]™YØØ\ÙJK™^XÝ
[\]H[\ÈÝ\š]™HØ\ÙH\œÚ\Ý[˜ÙHŠNÂˆ\ÜÙ\Jˆ™\ÝÜ™YØØ\ÙBˆ›X™[Âˆš]\Š
Bˆ˜[žJX™[X™[[\]WÜ[\×Ù›ÜˆOHÛÛYJ[\]WÚY
JBˆ
NÂˆ\ÜÙ\J™\ÝÜ™YØØ\ÙK˜Ú\Ý[\]\ÖÌK˜ÛÛ™][Û˜[Ü[\ÈOHÜ[WJNÂ‚ˆ\˜\WØÚ\Ý[\]J[\]WÚY
NÂˆ\ÜÙ\Ù\HJˆ\˜Ø\ÙBˆ›X™[Âˆš]\Š
Bˆ™š[\ŠX™[X™[[\]WÜ[\×Ù›ÜˆOHÛÛYJ[\]WÚY
JBˆ˜ÛÝ[

KˆKˆœ™X\Z[™ÈH[\]H™\XÙ\È]ÈÙ[™\˜]Y[\È[œÝXYÙˆ\XØ][™È[H‚ˆ
NÂˆ\™[]WØÚ\Ý[\]J[\]WÚY
NÂˆ\ÜÙ\JˆX\˜Ø\ÙBˆ›X™[Âˆš]\Š
Bˆ˜[žJX™[X™[[\]WÜ[\×Ù›ÜˆOHÛÛYJ[\]WÚY
JBˆ
NÂˆ\ÜÙ\J\˜Ø\ÙK˜Ú\Ý[\]\Ëš\×Ù[\J
JNÂˆB‚ˆÖÝ\ÝBˆ›ˆÜ›Ý\YØÚ\ÛYÙ[™ØÛÛ™][Ûœ×ÛX]ÚÛZ^YØ›ÛÛX[—Ù^™\ÜÚ[ÛŠ
HÂˆ\ÙHÝ\\ŽŽžÂˆÚ\YÙ[™ÛÛ™][Ûˆ\ÈËÚ\YÙ[™ÛÛ™][Û‘^™\ÜÚ[Ûˆ\ÈKˆÚ\YÙ[™ÛÛ™][Û”[H\È‹ˆNÂˆ]^™\ÜÚ[ÛˆHNŽ[
™XÈVÂˆNŽÛÛ™][ÛŠˆÂˆ]šX]WØÛ\ÜÎˆ”Ý]\È‹š[Ê
KˆÛÛ™][ÛŽˆÎŽ‘\]X[ˆ˜[YNˆPÕU‘H‹š[Ê
KˆJKˆNŽ[žJ™XÈVÂˆNŽÛÛ™][ÛŠˆÂˆ]šX]WØÛ\ÜÎˆ”š[Üš]H‹š[Ê
KˆÛÛ™][ÛŽˆÎŽ‘Ü™X]\•[‹ˆ˜[YNˆH‹š[Ê
KˆJKˆNŽ[
™XÈVÂˆNŽÛÛ™][ÛŠˆÂˆ]šX]WØÛ\ÜÎˆ”™YÚ[Ûˆ‹š[Ê
KˆÛÛ™][ÛŽˆÎŽ‘\]X[ˆ˜[YNˆ““Ô•‹š[Ê
KˆJKˆNŽÛÛ™][ÛŠˆÂˆ]šX]WØÛ\ÜÎˆ”ØÛÜ™H‹š[Ê
KˆÛÛ™][ÛŽˆÎŽ‘Ü™X]\•[“Ü‘\]X[ˆ˜[YNˆŽ‹š[Ê
KˆJKˆJKˆJKˆJNÂˆ]]œÈH™XÈVÂˆ
”Ý]\È‹š[Ê
KPÕU‘H‹š[Ê
JKˆ
”š[Üš]H‹š[Ê
KŒˆ‹š[Ê
JKˆ
”™YÚ[Ûˆ‹š[Ê
K““Ô•‹š[Ê
JKˆ
”ØÛÜ™H‹š[Ê
KŽ‹š[Ê
JKˆNÂˆ\ÜÙ\JÝ\\ŽŽ˜Ú\ÛYÙ[™ØÛÛ™][Û—Ù^™\ÜÚ[Û—ÛX]Ú\Êˆ	™^™\ÜÚ[Û‹ˆ	˜]œËˆˆ
JNÂˆ][˜XÝ]™HH™XÈVÊ”Ý]\È‹š[Ê
K’SPÕU‘H‹š[Ê
JWNÂˆ\ÜÙ\J\Ý\\ŽŽ˜Ú\ÛYÙ[™ØÛÛ™][Û—Ù^™\ÜÚ[Û—ÛX]Ú\Êˆ	™^™\ÜÚ[Û‹ˆ	š[˜XÝ]™Kˆˆ
JNÂˆ][˜[YÜš[Üš]HH™XÈVÂˆ
”Ý]\È‹š[Ê
KPÕU‘H‹š[Ê
JKˆ
”š[Üš]H‹š[Ê
KŒˆ‹š[Ê
JKˆ
”™YÚ[Ûˆ‹š[Ê
K““Ô•‹š[Ê
JKˆ
”ØÛÜ™H‹š[Ê
KÎH‹š[Ê
JKˆNÂˆ\ÜÙ\J\Ý\\ŽŽ˜Ú\ÛYÙ[™ØÛÛ™][Û—Ù^™\ÜÚ[Û—ÛX]Ú\Êˆ	™^™\ÜÚ[Û‹ˆ	š[˜[YÜš[Üš]Kˆˆ
JNÂˆ\ÜÙ\JÝ\\ŽŽ˜Ú\ÛYÙ[™ØÛÛ™][Û—Ù^™\ÜÚ[Û—Ú\×Ý˜[Y
ˆ	™^™\ÜÚ[Û‹ˆˆ
JNÂˆ][˜ÛÙYHÙ\™WÚœÛÛŽŽ×ÜÝš[™Ê	™^™\ÜÚ[ÛŠK[Ü˜\

NÂˆ]XÛÙYˆHHÙ\™WÚœÛÛŽŽ™œ›ÛWÜÝŠ	™[˜ÛÙY
K[Ü˜\

NÂˆ\ÜÙ\JXÛÙYOH^™\ÜÚ[ÛŠNÂˆB‚ˆÖÝ\ÝBˆ›ˆÜ›Ý\YØÚ\ÛYÙ[™ØÛÛ™][Ûœ×Ù[™›Ü˜ÙWÙ\Ø[™ÛXY—Û[Z]Ê
HÂˆ\ÙHÝ\\ŽŽžÂˆÚ\YÙ[™ÛÛ™][Ûˆ\ÈËÚ\YÙ[™ÛÛ™][Û‘^™\ÜÚ[Ûˆ\ÈKˆÚ\YÙ[™ÛÛ™][Û”[H\È‹ˆNÂˆ]XYˆHÂˆNŽÛÛ™][ÛŠˆÂˆ]šX]WØÛ\ÜÎˆ”Ý]\È‹š[Ê
KˆÛÛ™][ÛŽˆÎŽ’\ÔÙ]ˆ˜[YNˆÝš[™ÎŽ›™]Ê
KˆJBˆNÂˆ]Û×ÙY\HNŽ[
™XÈVÑNŽ[
™XÈVÑNŽ[
™XÈVÑNŽ[
™XÈVÑNŽ[
ˆ™XÈVÛXYŠ
WKˆ
WJWJWJWJNÂˆ\ÜÙ\J\Ý\\ŽŽ˜Ú\ÛYÙ[™ØÛÛ™][Û—Ù^™\ÜÚ[Û—Ú\×Ý˜[Y
ˆ	Û×ÙY\ˆ
JNÂˆ\ÜÙ\J\Ý\\ŽŽ˜Ú\ÛYÙ[™ØÛÛ™][Û—Ù^™\ÜÚ[Û—ÛX]Ú\Êˆ	Û×ÙY\ˆ	–Ê”Ý]\È‹š[Ê
K˜XÝ]™H‹š[Ê
JWKˆˆ
JNÂˆ]Û×ÛX[žHHNŽ[
ˆ
‹\Ý\\ŽŽ“PVÐÒT•ÓQÑS‘ÐÓÓ‘USÓ”ÊBˆ›X\
ßXYŠ
JBˆ˜ÛÛXÝ

Kˆ
NÂˆ\ÜÙ\JÝ\\ŽŽ˜Ú\ÛYÙ[™ØÛÛ™][Û—Ù^™\ÜÚ[Û—Ú\×Ý˜[Y
ˆ	Û×ÛX[žKˆ
JNÂˆ\ÜÙ\Ù\HJˆÝ\\ŽŽ˜Ú\ÛYÙ[™ØÛÛ™][Û—Ù^™\ÜÚ[Û—ÛXY—ØÛÝ[
	Û×ÛX[žJKˆÝ\\ŽŽ“PVÐÒT•ÓQÑS‘ÐÓÓ‘USÓ”È
ÈBˆ
NÂˆ\ÜÙ\JˆÝ\\ŽŽ˜Ú\ÛYÙ[™ØÛÛ™][Û—Ù^™\ÜÚ[Û—ÛXY—ØÛÝ[
	Û×ÛX[žJBˆˆÝ\\ŽŽ“PVÐÒT•ÓQÑS‘ÐÓÓ‘USÓ”Âˆ
NÂˆ][\HHNŽ[žJ™XÎŽ›™]Ê
JNÂˆ\ÜÙ\J\Ý\\ŽŽ˜Ú\ÛYÙ[™ØÛÛ™][Û—Ù^™\ÜÚ[Û—Ú\×Ý˜[Y
ˆ	™[\Kˆ
JNÂˆ\ÜÙ\J\Ý\\ŽŽ˜Ú\ÛYÙ[™ØÛÛ™][Û—Ù^™\ÜÚ[Û—ÛX]Ú\Êˆ	™[\Kˆ	–×Kˆˆ
JNÂˆB‚ˆÖÝ\ÝBˆ›ˆÜ›Ý\YØÚ\ÛYÙ[™ØÛÛ™][Ûœ×Ü™\Ù\™WÛYØXÞWÜØ]™YØØ\Ù\Ê
HÂˆ]YØXÞNˆÝ\\ŽŽÚ\YÙ[™[žHHÙ\™WÚœÛÛŽŽ™œ›ÛWÝ˜[YJÙ\™WÚœÛÛŽŽšœÛÛˆJÂˆ™\ØÜš\[ÛˆŽˆXÝ]™H™XÛÜ™È‹ˆœÞ[X›ÛŽˆ˜]šX]WØÚ\˜ÛH‹ˆ˜ÛÛÜˆŽˆÌLŒÌKˆ˜]šX]WØÛ\ÜÈŽˆ”Ý]\È‹ˆ˜ÛÛ™][Û˜[ØÛÛÜˆŽˆYKˆ˜ÛÛ™][ÛˆŽˆ™\]X[‹ˆ˜ÛÛ™][Û˜[Ý˜[YHŽˆPÕU‘H‹ˆ˜Y][Û˜[ØÛÛ™][ÛœÈŽˆ×Kˆ˜Y][Û˜[ØÛÛ™][Ûœ×ÛX]ÚØ[žHŽˆ˜[ÙBˆJJBˆ™^XÝ
›Û\ˆØ]™YYÙ[™[šY\ÈÚ]Ý]Ü›Ý\Y^™\ÜÚ[ÛœÈ\Ù\šX[^™HŠNÂˆ\ÜÙ\JYØXÞK˜ÛÛ™][Û—Ù^™\ÜÚ[Û‹š\×Û›Û™J
JNÂˆ]]šX]\ÈH™XÈVÊ”Ý]\È‹×ÜÝš[™Ê
KPÕU‘H‹×ÜÝš[™Ê
JWNÂˆ]X™[ÈH™XÈVÜÝ\\ŽŽÚ\X™[ÂˆYˆ]ZYŽ™œ›ÛWÝLLŽ

Kˆ^ˆ“YØXÞHÚ\YÙ[™‹š[Ê
KˆˆKˆNˆKˆ›ÛÜÚ^™NˆL‹ŒˆÛÛÜŽˆÌKˆ\×ÛYÙ[™ˆYKˆYÙ[™Ù[šY\Îˆ™XÈVÛYØXÞWKˆYÙ[™Ù[šY\×Ý[˜Ø]Yˆ˜[ÙKˆ[\]WÜ[\×Ù›ÜŽˆ›Û™KˆWNÂˆ\ÜÙ\JÝ\\ŽŽ˜Ú\ÛX]Ú[™×ØÛÛ™][Û˜[Ù[žJ	˜]šX]\Ë	›X™[ÊKš\×ÜÛÛYJ
JNÂˆ][˜ÛÙYHÙ\™WÚœÛÛŽŽ×Ý˜[YJ	›X™[ÖÌK›YÙ[™Ù[šY\ÖÌJK[Ü˜\

NÂˆ\ÜÙ\J[˜ÛÙY™Ù]
˜ÛÛ™][Û—Ù^™\ÜÚ[ÛˆŠKš\×ÜÛÛYJ
JNÂˆ\ÜÙ\J[˜ÛÙYÈ˜ÛÛ™][Û—Ù^™\ÜÚ[Ûˆ—Kš\×Û[

JNÂˆB‚ˆÖÝ\ÝBˆ›ˆÚ\Ý[\]WØÛÛ™][Û˜[Ü[WÛ[Z]Ú\×Ýš\ÚX›WØ[™Ø›Ý[™Y

HÂˆ]]]Ø\ÙHHÝ\\ŽŽ™[[×ØØ\ÙJ
NÂˆØ\ÙK˜XÝ]™WØÚ\Ý]HH›Ý[™Y[\È‹š[Ê
NÂˆØ\ÙK™[]Y\Ë˜ÛX\Š
NÂˆØ\ÙK›[šÜË˜ÛX\Š
NÂˆ][šY\ÈH
‹\Ý\\ŽŽ“PVÐÒT•ÕSTUWÐÓÓ‘USÓSÔ•STÊBˆ›X\
[™^Ý\\ŽŽÚ\YÙ[™[žHÂˆ\ØÜš\[ÛŽˆ›Ü›X]J”[HÚ[™^HŠKˆÞ[X›ÛˆÝ\\ŽŽÚ\YÙ[™Þ[X›ÛŽ]šX]TÜ]X\™KˆÛÛÜŽˆÚ[™^\ÈNÌŒKˆ]šX]WØÛ\ÜÎˆÛÛYJ›Ü›X]J]šX]HÚ[™^HŠJKˆÚÝ×ÛÛ—ØÚ\ˆYKˆÛÛ™][Û˜[ØÛÛÜŽˆYKˆX]ÚÙ^XÝÝ˜[YNˆYKˆÛÛ™][ÛŽˆÝ\\ŽŽÚ\YÙ[™ÛÛ™][ÛŽŽ‘\]X[ˆÛÛ™][Û˜[Ý˜[YNˆ˜XÝ]™H‹š[Ê
KˆY][Û˜[ØÛÛ™][ÛœÎˆ™XÎŽ›™]Ê
KˆY][Û˜[ØÛÛ™][Ûœ×ÛX]ÚØ[žNˆ˜[ÙKˆÛÛ™][Û—Ù^™\ÜÚ[ÛŽˆ›Û™KˆÛÛ™][Û˜[Û[™WÝÚYˆ›Û™KˆJBˆ˜ÛÛXÝŽ™XÏÏŠ
NÂˆØ\ÙK›X™[ÈH[šY\Âˆ˜Ú[šÜÊÝ\\ŽŽ“PVÐÒT•ÓQÑS‘ÑS•’QTÊBˆ™[[Y\˜]J
Bˆ›X\

[™^YÙ[™Ù[šY\Ê_Ý\\ŽŽÚ\X™[ÂˆYˆ]ZYŽ™œ›ÛWÝLLŽ
L
È[™^\ÈLLŽ
Kˆ^ˆ›Ü›X]J“YÙ[™Ú[™^HŠKˆˆKˆNˆKˆ›ÛÜÚ^™NˆL‹ŒˆÛÛÜŽˆÌKˆ\×ÛYÙ[™ˆYKˆYÙ[™Ù[šY\ÎˆYÙ[™Ù[šY\Ë×Ý™XÊ
KˆYÙ[™Ù[šY\×Ý[˜Ø]Yˆ˜[ÙKˆ[\]WÜ[\×Ù›ÜŽˆ›Û™KˆJBˆ˜ÛÛXÝ

NÂ‚ˆ]]]\BˆÝ\\ŽŽ\Ž˜]]ÛX][Û—ØÛÛ^
Ø\ÙK‹Ý\ØÚ\][\]K\[K[[Z]˜Ø\ÙKšœÛÛˆŠNÂˆ\œØ]™WØÚ\Ý[\]J
NÂˆ][\]WÚYH\˜Ø\ÙK˜Ú\Ý[\]\ÖÌKšYÂˆ\ÜÙ\Ù\HJˆ\˜Ø\ÙK˜Ú\Ý[\]\ÖÌK˜ÛÛ™][Û˜[Ü[\Ë›[Š
KˆÝ\\ŽŽ“PVÐÒT•ÕSTUWÐÓÓ‘USÓSÔ•STÂˆ
NÂˆ\ÜÙ\J\˜Ø\ÙK˜Ú\Ý[\]\ÖÌK˜ÛÛ™][Û˜[Ü[\×Ý[˜Ø]Y
NÂˆ\ÜÙ\J\œÝ]\Ë˜ÛÛZ[œÊ”•SHSRU‘PPÒQŠJNÂ‚ˆ\˜Ø\ÙK›X™[Ë˜ÛX\Š
NÂˆ\˜\WØÚ\Ý[\]J[\]WÚY
NÂˆ]Ù[™\˜]YH\ˆ˜Ø\ÙBˆ›X™[Âˆš]\Š
Bˆ™š[\ŠX™[X™[[\]WÜ[\×Ù›ÜˆOHÛÛYJ[\]WÚY
JBˆ˜ÛÛXÝŽ™XÏÏŠ
NÂˆ\ÜÙ\Ù\HJÙ[™\˜]Y›[Š
K
NÂˆ\ÜÙ\Ù\HJˆÙ[™\˜]Yˆš]\Š
Bˆ›X\
X™[X™[›YÙ[™Ù[šY\Ë›[Š
JBˆœÝ[NŽ\Ú^™OŠ
KˆÝ\\ŽŽ“PVÐÒT•ÕSTUWÐÓÓ‘USÓSÔ•STÂˆ
NÂˆ\ÜÙ\JÙ[™\˜]Y›\Ý

K[Ü˜\

K›YÙ[™Ù[šY\×Ý[˜Ø]Y
NÂˆ\ÜÙ\J\œÝ]\Ë˜ÛÛZ[œÊ”ÐU‘Q•SHSRU‘PPÒQŠJNÂ‚ˆ\˜\WØÚ\Ý[\]J[\]WÚY
NÂˆ\ÜÙ\Ù\HJˆ\˜Ø\ÙBˆ›X™[Âˆš]\Š
Bˆ™š[\ŠX™[X™[[\]WÜ[\×Ù›ÜˆOHÛÛYJ[\]WÚY
JBˆ˜ÛÝ[

Kˆˆœ™X\Z[™ÈÙ\È›Ý][\HÙ[™\˜]Y[HYÙ[™È‚ˆ
NÂˆB‚ˆÖÝ\ÝBˆ›ˆÚ\Ý˜[œÙ›Ü›WÜ›Ý[™Ýš\×Ø[™ÚÙY\×ÝWÞ›ÛÛWØ[˜ÚÜ—ÜÝ][Û˜\žJ
HÂˆ]™XÝHYÝZNŽ”™XÝŽ™œ›ÛWÛZ[—ÜÚ^™JYÝZNŽœÜÌŠÍËŒLKŒ
KYÝZNŽ™XÌŠLŒŒÍLŒ
JNÂˆ]˜[œÙ›Ü›HHÝ\\ŽŽÚ\˜[œÙ›Ü›NŽ›™]Ê™XÝKËYÝZNŽ™XÌŠMKŒŒËŒ
JNÂˆ›Üˆ
JH[ˆÊŒŒ
K
ŒKŽLŠK
KJK
KŒKŒ
WHÂˆ]ØÜ™Y[ˆH˜[œÙ›Ü›K››Ü›X[^™YÝ×ÜØÜ™Y[ŠJNÂˆ]™XÛÝ™\™YH˜[œÙ›Ü›BˆœØÜ™Y[—Ý×Û›Ü›X[^™Y
ØÜ™Y[ŠBˆ™^XÝ
˜[YšY]ÜÜX\È˜XÚÈÈ›Ü›X[^™YÚ\ÛÛÜ™[˜]\ÈŠNÂˆ]™XÛÛœÝXÝYH˜[œÙ›Ü›K››Ü›X[^™YÝ×ÜØÜ™Y[Š™XÛÝ™\™Yž™XÛÝ™\™YžJNÂˆ\ÜÙ\J™XÛÛœÝXÝY™\Ý[˜ÙJØÜ™Y[ŠHHŒJNÂˆB‚ˆ]Ú[\ˆHYÝZNŽœÜÌŠÌLËŒÎKŒ
NÂˆ]™Y›Ü™HH˜[œÙ›Ü›BˆœØÜ™Y[—Ý×Û›Ü›X[^™Y
Ú[\ŠBˆ™^XÝ
œÚ[\ˆ\È[œÚYHH›Û‹YYÙ[™\˜]HÚ\šY]ÜÜŠNÂˆ]›ÛÛYYH˜[œÙ›Ü›Kž›ÛÛYYØ]
Ú[\‹‹ŠNÂˆ]Y\ˆH›ÛÛYYˆœØÜ™Y[—Ý×Û›Ü›X[^™Y
Ú[\ŠBˆ™^XÝ
ž›ÛÛH™]Z[œÈH˜[YÚ\šY]ÜÜŠNÂˆ\ÜÙ\J
™Y›Ü™KžHY\‹ž
K˜XœÊ
HŒJNÂˆ\ÜÙ\J
™Y›Ü™KžHHY\‹žJK˜XœÊ
HŒJNÂ‚ˆ]YÙ[™\˜]HHYÝZNŽ”™XÝŽ™œ›ÛWÛZ[—ÛX^
YÝZNŽœÜÌŠKŒKŒ
KYÝZNŽœÜÌŠKŒKŒ
JNÂˆ\ÜÙ\JˆÝ\\ŽŽÚ\˜[œÙ›Ü›NŽ›™]ÊYÙ[™\˜]KKŒYÝZNŽ•™XÌŽŽ–‘T“ÊBˆœØÜ™Y[—Ý×Û›Ü›X[^™Y
YÝZNŽœÜÌŠKŒLŒ
JBˆš\×Û›Û™J
Bˆ
NÂˆB‚ˆÖÝ\ÝBˆ›ˆÚ\ØÛÛÜ™[˜]WÛX\ØØXÚWÜ™]\Ù\×Ø[™Ú[˜[Y]\×ÝÚ]ÜÜÚ][ÛœÊ
HÂˆ]]]Ø\ÙHHÝ\\ŽŽ™[[×ØØ\ÙJ
NÂˆØ\ÙK˜Ú\ØÛÛÜ™[˜]WØ›Ý[™ÈH›Û™NÂˆ]]]\HÝ\\ŽŽ\Ž˜]]ÛX][Û—ØÛÛ^
Ø\ÙK‹Ý\ØÚ\XÛÛÜ™[˜]KXØXÚK˜Ø\ÙKšœÛÛˆŠNÂ‚ˆ]ÜšYÚ[˜[H\˜ØXÚYØÚ\ØÛÛÜ™[˜]WÛX\

NÂˆ\ÜÙ\J\˜ØXÚYØÚ\ØÛÛÜ™[˜]WÛX\

HOHÜšYÚ[˜[
NÂˆ\ÜÙ\J\˜Ú\ØÛÛÜ™[˜]WØØXÚKš\×ÜÛÛYJ
JNÂˆ\ÜÙ\Jˆ\˜Ø\ÙK˜Ú\ØÛÛÜ™[˜]WØ›Ý[™Ëš\×Û›Û™J
Kˆ™\š]™YØXÚH]\Ý›Ý\HÜˆ™]Üš]HH\œÚ\ÝYØ\ÙH‚ˆ
NÂ‚ˆ\˜Ø\ÙK™[]Y\ÖÌKžHÜšYÚ[˜[›Z[‹žHLŒÂˆ\š[˜[Y]WØÚ\Ù[]WÜÜÚ][Û—ØØXÚJ
NÂˆ]\]YH\˜ØXÚYØÚ\ØÛÛÜ™[˜]WÛX\

NÂˆ\ÜÙ\Jˆ\]YOHÜšYÚ[˜[ˆœÜÚ][Ûˆ[˜[Y][Ûˆ™XÛÛ\]\È›Ý[™È‚ˆ
NÂˆ\ÜÙ\J\]Y›Z[‹žÜšYÚ[˜[›Z[‹ž
NÂˆB‚ˆÖÝ\ÝBˆ›ˆÚ\Ù[]WÚ]Ý\Ù\×Ýš\ÚX›WØØ\™Ø›Ý[™×Ø[™ÝÜ[ÜÝÜZ[ÛÜ™\Š
HÂˆ]]]š\œÝH^[Ý]Ù[]J‘’T”Õ‹”T”ÓÓˆ‹˜[ÙJNÂˆ]]]ÙXÛÛ™H^[Ý]Ù[]J”ÑPÓÓ‘‹”T”ÓÓˆ‹˜[ÙJNÂˆ]š\œÝÚYHš\œÝšYÂˆ]ÙXÛÛ™ÚYHÙXÛÛ™šYÂˆš\œÝžHNÂˆš\œÝžHHNÂˆÙXÛÛ™žHNÂˆÙXÛÛ™žHHNÂˆ][]Y\ÈH™XÈVÙš\œÝÙXÛÛ™NÂˆ]Ù[\ˆHYÝZNŽœÜÌŠŒÌŒ
NÂˆ]ÜÚ][ÛœÈHÝŽ˜ÛÛXÝ[ÛœÎŽ’\ÚX\Ž™œ›ÛJÊš\œÝÚYÙ[\ŠK
ÙXÛÛ™ÚYÙ[\ŠWJNÂ‚ˆ\ÜÙ\Ù\HJˆÝ\\ŽŽ˜Ú\Ù[]WØ]ÜÜÚ][ÛŠ	™[]Y\Ë	œÜÚ][ÛœËÙ[\‹KŒ
KˆÛÛYJÙXÛÛ™ÚY
KˆH\ÝZ[YÝ™\›\[™ÈØ\™™XÙZ]™\ÈH]‚ˆ
NÂˆ\ÜÙ\Ù\HJˆÝ\\ŽŽ˜Ú\Ù[]WØ]ÜÜÚ][ÛŠˆ	™[]Y\Ëˆ	œÜÚ][ÛœËˆÙ[\ˆ
ÈYÝZNŽ™XÌŠÌŒËŒ
KˆKŒˆ
KˆÛÛYJÙXÛÛ™ÚY
KˆHXÝX[Ø\™YÙH™[XZ[œÈÙ[XÝX›H‚ˆ
NÂˆ\ÜÙ\Ù\HJˆÝ\\ŽŽ˜Ú\Ù[]WØ]ÜÜÚ][ÛŠˆ	™[]Y\Ëˆ	œÜÚ][ÛœËˆÙ[\ˆ
ÈYÝZNŽ™XÌŠŒŽKŒ
KˆKŒˆ
Kˆ›Û™KˆœÚ[ÈÝ]ÚYHHš\ÚX›HØ\™È›Ý\ÙHH\™Ù\ˆ˜YX[]\™Ù]‚ˆ
NÂˆ\ÜÙ\Ù\HJˆÝ\\ŽŽ˜Ú\Ù[]WØ]ÜÜÚ][Û—ÝÚ]Û[ÙJˆ	™[]Y\Ëˆ	œÜÚ][ÛœËˆÙ[\ˆ
ÈYÝZNŽ™XÌŠËŒŒ
KˆKŒˆYKˆ
KˆÛÛYJÙXÛÛ™ÚY
Kˆ˜ÛÛ\XÝ›Ù\È™]Z[ˆHÛX[š\ÚX›K\Ú^™Y]\™Ù]‚ˆ
NÂˆ\ÜÙ\Ù\HJˆÝ\\ŽŽ˜Ú\Ù[]WØ]ÜÜÚ][Û—ÝÚ]Û[ÙJˆ	™[]Y\Ëˆ	œÜÚ][ÛœËˆÙ[\ˆ
ÈYÝZNŽ™XÌŠKŒŒ
KˆKŒˆYKˆ
Kˆ›Û™Kˆ˜ÛÛ\XÝ›Ù\ÈÈ›Ý™]Z[ˆHÝ™\œÚ^™YY[ˆØ\™]\™XH‚ˆ
NÂˆB‚ˆÖÝ\ÝBˆ›ˆ[›Ûž[[Ý\×Ù\XØ]WÜÙ[XÝ[Û—Ý˜XÚÜ×ÜÚY×Ø[™ØÛX\œ×ÝÚ[—Ø[XšYÝ[Ý\Ê
HÂˆ][]WØHH]ZYŽ™œ›ÛWÝLLŽ
L
NÂˆ][]WØˆH]ZYŽ™œ›ÛWÝLLŽ
LJNÂˆ]XZÙWÛ[šÈHÝ\\ŽŽ“[šÈÂˆœ›ÛNˆ[]WØKˆÎˆ[]WØ‹ˆÛÛ›™XÝ[Û—ÚYˆÝš[™ÎŽ›™]Ê
KˆX™[ˆ‘TPÐUH’VT‘H‹š[Ê
Kˆ]NˆŒŒKLKLH‹š[Ê
KˆÛÛ™šY[˜ÙNˆ‹ˆ\™XÝYˆ˜[ÙKˆ›Ý\ÎˆœØ[YH[›Ûž[[Ý\È™XÛÜ™‹š[Ê
KˆÛÝ\˜ÙWÛ›Ý\ÎˆÝš[™ÎŽ›™]Ê
KˆÛÝ\˜ÙWÜ™Y™\™[˜ÙNˆÝš[™ÎŽ›™]Ê
Kˆ[™Ù\ÝÜÛÝ\˜ÙNˆ›Û™Kˆ]šX]\Îˆ™XÎŽ›™]Ê
KˆNÂˆ]]]™Yš^HXZÙWÛ[šÊ
NÂˆ™Yš^›X™[H•S”‘SUQ‘Q’V‹š[Ê
NÂˆ]]][šÜÈH™XÈVÜ™Yš^XZÙWÛ[šÊ
KXZÙWÛ[šÊ
KXZÙWÛ[šÊ
WNÂˆ]Ù[XÝYHÝ\\ŽŽœÙ[XÝYÛ[š×ÚY[]J	›[šÜËÊK™^XÝ
œÙ[XÝY\XØ]HŠNÂˆ[šÜËœ™[[Ý™J
NÂˆ\ÜÙ\Ù\HJÝ\\ŽŽœ™Yœ™\ÚYÛ[š×Ú[™^
	›[šÜË	œÙ[XÝY
KÛÛYJŠJNÂˆ[šÜËœ™[[Ý™J
NÂˆ[šÜËœ™[[Ý™J
NÂˆ\ÜÙ\Ù\HJÝ\\ŽŽœ™Yœ™\ÚYÛ[š×Ú[™^
	›[šÜË	œÙ[XÝY
K›Û™JNÂˆB‚ˆÖÝ\ÝBˆ›ˆ[žÙ\XØ]WØÛÛ›™XÝ[Û—ÚY×Ü™XÙZ]™WÜÝX›WÜ™XÛÜ™ÜØÛÜ\Ê
HÂˆ]YÙHHYˆ	œÝ‹ÛÛ›™XÝ[Û—ÚYˆ	œÝŸÂˆ]]]YÙHHÝ\\ŽŽ‘Ü˜\[™XÛÜ™ÂˆYˆYš[Ê
KˆÛÝ\˜ÙNˆ‘S•UKPH‹š[Ê
Kˆ\™Ù]ˆ‘S•UKPˆ‹š[Ê
Kˆ‹œÝ\\ŽŽ‘Ü˜\[™XÛÜ™Ž™Y˜][

BˆNÂˆYÙK™]Bˆš[œÙ\
˜ÛÛ›™XÝ[Û—ÚY‹š[Ê
KÛÛ›™XÝ[Û—ÚYš[Ê
JNÂˆYÙBˆNÂˆ]]]YÙ\ÈH™XÈVÂˆYÙJ’USKLH‹œÚ\™YŠKˆYÙJ’USKLˆ‹œÚ\™YŠKˆYÙJ’USKLÈ‹[š\]YHŠKˆNÂˆÝ\\ŽŽœØÛÜWÙ\XØ]WØ[žØÛÛ›™XÝ[Û—ÚYÊ	›]]YÙ\ÊNÂˆ\ÜÙ\Ù\HJYÙ\ÖÌK™]VÈ˜ÛÛ›™XÝ[Û—ÚY—KœÚ\™YŠNÂˆ\ÜÙ\Ù\HJYÙ\ÖÌWK™]VÈ˜ÛÛ›™XÝ[Û—ÚY—KœÚ\™YŠNÂˆ\ÜÙ\Û™HJˆYÙ\ÖÌK™]VÈš[™Ù\ÝÜÛÝ\˜ÙH—KˆYÙ\ÖÌWK™]VÈš[™Ù\ÝÜÛÝ\˜ÙH—Bˆ
NÂˆ\ÜÙ\JYÙ\ÖÌK™]VÈš[™Ù\ÝÜÛÝ\˜ÙH—KœÝ\×ÝÚ]
˜[ž™\XØ]KXÛÛ›™XÝ[ÛŽˆŠJNÂˆ\ÜÙ\JYÙ\ÖÌWK™]VÈš[™Ù\ÝÜÛÝ\˜ÙH—KœÝ\×ÝÚ]
˜[ž™\XØ]KXÛÛ›™XÝ[ÛŽˆŠJNÂˆ\ÜÙ\JYYÙ\ÖÌ—K™]K˜ÛÛZ[œ×ÚÙ^Jš[™Ù\ÝÜÛÝ\˜ÙHŠJNÂ‚ˆ]]]™\X]YH™XÈVÂˆYÙJ’USKLH‹œÚ\™YŠKˆYÙJ’USKLˆ‹œÚ\™YŠKˆYÙJ’USKLÈ‹[š\]YHŠKˆNÂˆÝ\\ŽŽœØÛÜWÙ\XØ]WØ[žØÛÛ›™XÝ[Û—ÚYÊ	›]]™\X]Y
NÂˆ\ÜÙ\Ù\HJˆYÙ\ÖÌK™]VÈš[™Ù\ÝÜÛÝ\˜ÙH—Kˆ™\X]YÌK™]VÈš[™Ù\ÝÜÛÝ\˜ÙH—Bˆ
NÂˆ\ÜÙ\Ù\HJˆYÙ\ÖÌWK™]VÈš[™Ù\ÝÜÛÝ\˜ÙH—Kˆ™\X]YÌWK™]VÈš[™Ù\ÝÜÛÝ\˜ÙH—Bˆ
NÂˆB‚ˆÖÝ\ÝBˆ›ˆ[žÚ[\ÜÝÛÜšÙ\—Ü™\Ü×Ü\œÙWÙ\œ›Üœ×ÝÚ]Ú]×Ý\™Ù]ØÚ\

HÂˆ]\™Ù]ØÚ\ÚYH]ZYŽ›™]×Ý

NÂˆ]Z\ÜÚ[™×Ü]HÝŽ™[ŽŽ[\Ù\Š
Bˆš›Ú[Š›Ü›X]J˜\˜Ú[›ÝX›ÛÚË[Z\ÜÚ[™Ë^ßK˜[ž‹]ZYŽ›™]×Ý

JJBˆ×ÜÝš[™×ÛÜÜÞJ
Bˆš[×ÛÝÛ™Y

NÂˆ]™XÙZ]™\ˆHÝ\\ŽŽœÜ]Û—Ø[žÚ[\ÜÝÛÜšÙ\ŠZ\ÜÚ[™×Ü]\™Ù]ØÚ\ÚY
Bˆ™^XÝ
˜˜XÚÙÜ›Ý[™S–ÛÜšÙ\ˆÝ\ÈŠNÂˆ]
™XÙZ]™YØÚ\ÚY™\Ý[
HH™XÙZ]™\‚ˆœ™XÝ—Ý[Y[Ý]
ÝŽ[YNŽ‘\˜][ÛŽŽ™œ›ÛWÜÙXÜÊJJBˆ™^XÝ
˜˜XÚÙÜ›Ý[™ÛÜšÙ\ˆ™]\›œÈH™\Ý[ŠNÂˆ\ÜÙ\Ù\HJ™XÙZ]™YØÚ\ÚY\™Ù]ØÚ\ÚY
NÂˆ\ÜÙ\J™\Ý[š\×Ù\œŠ
JNÂˆB‚ˆÖÝ\ÝBˆ›ˆ[žÚ[\ÜÝÛÜšÙ\—Ü™]\›œ×ØWÝ˜[Y]YØÚ\Ü^[ØY

HÂˆ]Ø\ÙHHÝ\\ŽŽ™[[×ØØ\ÙJ
NÂˆ]ÛÜš×Ù\ˆBˆÝŽ™[ŽŽ[\Ù\Š
Kš›Ú[Š›Ü›X]J˜\˜Ú[›ÝX›ÛÚËX[ž]ÛÜšÙ\‹^ßH‹]ZYŽ›™]×Ý

JJNÂˆÝŽ™œÎŽ˜Ü™X]WÙ\Š	ÛÜš×Ù\ŠK™^XÝ
˜Ü™X]H\ÛÛ]YS–ÛÜšÙ\ˆ\™XÝÜžHŠNÂˆ]Ø\ÙWÜ]HÛÜš×Ù\‹š›Ú[ŠœÛÝ\˜ÙK˜Ø\ÙKšœÛÛˆŠNÂˆ][žÜ]HÛÜš×Ù\‹š›Ú[ŠœÛÝ\˜ÙK˜[žŠNÂˆÝ\\ŽŽÜš]WØØ\ÙWØ[ž
ˆ	˜Ø\ÙKˆ	˜Ø\ÙWÜ]×ÜÝš[™×ÛÜÜÞJ
Kˆ	˜[žÜ]×ÜÝš[™×ÛÜÜÞJ
Kˆ
Bˆ™^XÝ
Üš]HšXÝ[Û˜[S–ÛÜšÙ\ˆ[œ]ŠNÂˆ]\™Ù]ØÚ\ÚYHØ\ÙK˜XÝ]™WØÚ\ÚYÂˆ]™XÙZ]™\ˆHÝ\\ŽŽœÜ]Û—Ø[žÚ[\ÜÝÛÜšÙ\Šˆ[žÜ]×ÜÝš[™×ÛÜÜÞJ
Kš[×ÛÝÛ™Y

Kˆ\™Ù]ØÚ\ÚYˆ
Bˆ™^XÝ
˜˜XÚÙÜ›Ý[™S–ÛÜšÙ\ˆÝ\ÈŠNÂˆ]
™XÙZ]™YØÚ\ÚY™\Ý[
HH™XÙZ]™\‚ˆœ™XÝ—Ý[Y[Ý]
ÝŽ[YNŽ‘\˜][ÛŽŽ™œ›ÛWÜÙXÜÊJJBˆ™^XÝ
˜˜XÚÙÜ›Ý[™ÛÜšÙ\ˆ™]\›œÈH™\Ý[ŠNÂˆ]^[ØYH™\Ý[™^XÝ
˜[YS–S\œÙ\ÈÝXØÙ\ÜÙ[HŠNÂˆ\ÜÙ\Ù\HJ™XÙZ]™YØÚ\ÚY\™Ù]ØÚ\ÚY
NÂˆ\ÜÙ\J^[ØYš\×ØÚ\Ú][\ÊNÂˆ\ÜÙ\J\^[ØY˜ÜÝ—Øž]\Ëš\×Ù[\J
JNÂˆ\ÜÙ\JÝš[™ÎŽ™œ›ÛWÝ]ŽÛÜÜÞJ	œ^[ØY˜ÜÝ—Øž]\ÊK˜ÛÛZ[œÊ]™\žH›ÝØ[ˆŠJNÂˆÝŽ™œÎŽœ™[[Ý™WÙ\—Ø[
	ÛÜš×Ù\ŠK™^XÝ
œ™[[Ý™H\ÛÛ]YS–ÛÜšÙ\ˆ\™XÝÜžHŠNÂˆB‚ˆÖÝ\ÝBˆ›ˆÜ˜\[Ø[™ÚÛ[Ú[\ÜÝÛÜšÙ\œ×Ü™]\›—Ý˜[Y]YÜ^[ØY×Ø[™Ù\œ›ÜœÊ
HÂˆ]Ø\ÙHHÝ\\ŽŽ™[[×ØØ\ÙJ
NÂˆ]ÛÜš×Ù\ˆHÝŽ™[ŽŽ[\Ù\Š
Kš›Ú[Š›Ü›X]Jˆ˜\˜Ú[›ÝX›ÛÚËZ[\˜Ú[™ÙK]ÛÜšÙ\‹^ßH‹ˆ]ZYŽ›™]×Ý

Bˆ
JNÂˆÝŽ™œÎŽ˜Ü™X]WÙ\Š	ÛÜš×Ù\ŠK™^XÝ
˜Ü™X]H\ÛÛ]YÛÜšÙ\ˆ\™XÝÜžHŠNÂˆ]Ø\ÙWÜ]HÛÜš×Ù\‹š›Ú[ŠœÛÝ\˜ÙK˜Ø\ÙKšœÛÛˆŠNÂˆ]Ü˜\[Ü]HÛÜš×Ù\‹š›Ú[ŠœÛÝ\˜ÙK™Ü˜\[ŠNÂˆ]Û[Ü]HÛÜš×Ù\‹š›Ú[ŠœÛÝ\˜ÙKšÛ[ŠNÂˆÝŽ™œÎŽÜš]Jˆ	™Ü˜\[Ü]ˆÜ˜\[[œÏWš‹ËÙÜ˜\[™Ü˜\˜]Ú[™Ë›Ü™ËÞ[œ×Ù^HYW›˜[YWˆ›ÜW››ÙWˆ]‹›˜[YOW›˜[YWˆ]‹\OWœÝš[™×‹ÏÜ˜\YÙYY˜][W™\™XÝY›ÙHYW˜W]HÙ^OW›˜[YW]™\žH›ÝØ[Ù]OÛ›ÙO›ÙHYW˜—]HÙ^OW›˜[YW’›Ü™[ˆYOÙ]OÛ›ÙOYÙHYW™LWˆÛÝ\˜ÙOW˜Wˆ\™Ù]W˜—‹ÏÙÜ˜\ÙÜ˜\[ˆ‹ˆ
Bˆ™^XÝ
Üš]HÜ˜\Sš^\™HŠNÂˆ]]]Ù[ÙÜ˜\X×ØØ\ÙHHØ\ÙK˜ÛÛ™J
NÂˆ›Üˆ
[™^[]JH[ˆÙ[ÙÜ˜\X×ØØ\ÙK™[]Y\Ëš]\—Û]]

K™[[Y\˜]J
HÂˆ[]Bˆ˜]šX]\Âˆœ\Ú

›]]YH‹š[Ê
K
Œ
È[™^\ÈÈLŒ
K×ÜÝš[™Ê
JJNÂˆ[]K˜]šX]\Ëœ\Ú

ˆ›Û™Ú]YH‹š[Ê
Kˆ
MÌËŒH[™^\ÈÈLŒ
K×ÜÝš[™Ê
Kˆ
JNÂˆBˆÝ\\ŽŽÜš]WØØ\ÙWÚÛ[
ˆ	™Ù[ÙÜ˜\X×ØØ\ÙKˆ	˜Ø\ÙWÜ]×ÜÝš[™×ÛÜÜÞJ
Kˆ	šÛ[Ü]×ÜÝš[™×ÛÜÜÞJ
Kˆ
Bˆ™^XÝ
Üš]HÓSš^\™HŠNÂˆ›Üˆ
›Ü›X]]
H[ˆÊ‘ÔTS‹Ü˜\[Ü]
K
’ÓS‹Û[Ü]
WHÂˆ]\™Ù]ØÚ\ÚYHØ\ÙK˜XÝ]™WØÚ\ÚYÂˆ]™XÙZ]™\ˆHÝ\\ŽŽœÜ]Û—Ú[\˜Ú[™ÙWÚ[\ÜÝÛÜšÙ\Šˆ]×ÜÝš[™×ÛÜÜÞJ
Kš[×ÛÝÛ™Y

Kˆ\™Ù]ØÚ\ÚYˆ›Ü›X]ˆ
Bˆ™^XÝ
˜˜XÚÙÜ›Ý[™ÛÜšÙ\ˆÝ\ÈŠNÂˆ]
™XÙZ]™YØÚ\ÚY™XÙZ]™YÙ›Ü›X]™\Ý[
HH™XÙZ]™\‚ˆœ™XÝ—Ý[Y[Ý]
ÝŽ[YNŽ‘\˜][ÛŽŽ™œ›ÛWÜÙXÜÊL
JBˆ™^XÝ
˜˜XÚÙÜ›Ý[™ÛÜšÙ\ˆ™]\›œÈH™\Ý[ŠNÂˆ\ÜÙ\Ù\HJ™XÙZ]™YØÚ\ÚY\™Ù]ØÚ\ÚY
NÂˆ\ÜÙ\Ù\HJ™XÙZ]™YÙ›Ü›X]›Ü›X]
NÂˆ]^[ØYH™\Ý[™^XÝ
˜[Y[\˜Ú[™ÙHš[H\œÙ\ÈŠNÂˆ\ÜÙ\J^[ØYš\×ØÚ\Ú][\ÊNÂˆ\ÜÙ\J\^[ØY˜ÜÝ—Øž]\Ëš\×Ù[\J
JNÂˆBˆ]Z\ÜÚ[™×Ü]HÛÜš×Ù\‹š›Ú[Š›Z\ÜÚ[™Ë™Ü˜\[ŠNÂˆ]™XÙZ]™\ˆHÝ\\ŽŽœÜ]Û—Ú[\˜Ú[™ÙWÚ[\ÜÝÛÜšÙ\ŠˆZ\ÜÚ[™×Ü]×ÜÝš[™×ÛÜÜÞJ
Kš[×ÛÝÛ™Y

KˆØ\ÙK˜XÝ]™WØÚ\ÚYˆ‘ÔTS‹ˆ
Bˆ™^XÝ
™\œ›Ü‹\]ÛÜšÙ\ˆÝ\ÈŠNÂˆ]
Ë›Ü›X]™\Ý[
HH™XÙZ]™\‚ˆœ™XÝ—Ý[Y[Ý]
ÝŽ[YNŽ‘\˜][ÛŽŽ™œ›ÛWÜÙXÜÊJJBˆ™^XÝ
™\œ›Ü‹\]ÛÜšÙ\ˆ™]\›œÈH™\Ý[ŠNÂˆ\ÜÙ\Ù\HJ›Ü›X]‘ÔTSŠNÂˆ\ÜÙ\J™\Ý[š\×Ù\œŠ
JNÂˆÝŽ™œÎŽœ™[[Ý™WÙ\—Ø[
	ÛÜš×Ù\ŠK™^XÝ
œ™[[Ý™H\ÛÛ]YÛÜšÙ\ˆ\™XÝÜžHŠNÂˆB‚ˆÖÝ\ÝBˆ›ˆÜ˜\[ÛY[WÚ[\ÜÜÚÝÜ×ÛØY[™×Ø[™Ù\ØØ\™×Ü™\Ý[ØY\—ØÚ\ÜÝÚ]Ú

HÂˆ]Ø\ÙHHÝ\\ŽŽ™[[×ØØ\ÙJ
NÂˆ]ÛÜš×Ù\ˆHÝŽ™[ŽŽ[\Ù\Š
Kš›Ú[Š›Ü›X]Jˆ˜\˜Ú[›ÝX›ÛÚËYÜ˜\[]ZK]ÛÜšÙ\‹^ßH‹ˆ]ZYŽ›™]×Ý

Bˆ
JNÂˆÝŽ™œÎŽ˜Ü™X]WÙ\Š	ÛÜš×Ù\ŠK™^XÝ
˜Ü™X]H\ÛÛ]Y[\Ü\™XÝÜžHŠNÂˆ]Ü˜\[Ü]HÛÜš×Ù\‹š›Ú[ŠœÛÝ\˜ÙK™Ü˜\[ŠNÂˆÝŽ™œÎŽÜš]Jˆ	™Ü˜\[Ü]ˆÜ˜\[[œÏWš‹ËÙÜ˜\[™Ü˜\˜]Ú[™Ë›Ü™ËÞ[œ×Ü˜\YÙYY˜][W™\™XÝY›ÙHYW˜W‹Ï›ÙHYW˜—‹ÏYÙHYW™LWˆÛÝ\˜ÙOW˜Wˆ\™Ù]W˜—‹ÏÙÜ˜\ÙÜ˜\[ˆ‹ˆ
Bˆ™^XÝ
Üš]HÜ˜\Sš^\™HŠNÂˆ]]]\H\Ž˜]]ÛX][Û—ØÛÛ^
Ø\ÙK‹Ý\ÙÜ˜\[]ZK]ÛÜšÙ\‹˜Ø\ÙKšœÛÛˆŠNÂˆ\˜˜XÚÙÜ›Ý[™Ú[\Ü×Ù[˜X›YHYNÂˆ\š[\ÜÜ]HÜ˜\[Ü]×ÜÝš[™×ÛÜÜÞJ
Kš[×ÛÝÛ™Y

NÂˆ]ÜšYÚ[˜[ØÚ\ÚYH\˜Ø\ÙK˜XÝ]™WØÚ\ÚYÂˆ\š[\ÜÙÜ˜\[

NÂˆ\ÜÙ\J\š[\˜Ú[™ÙWÚ[\ÜÝÛÜšÙ\‹š\×ÜÛÛYJ
JNÂˆ\ÜÙ\Jˆ\œÝ]\Âˆ˜ÛÛZ[œÊ”‘PQS‘ÈS‘SQUS‘ÈÔTSSˆPÒÑÔ“ÕS‘ŠBˆ
NÂ‚ˆ\˜Ü™X]WØÚ\
˜[ÙJNÂˆ]ÛÛ^HYÝZNŽÛÛ^Ž™Y˜][

NÂˆ]]]œ˜[YHHYœ˜[YNŽ‘œ˜[YNŽ—Û™]×ÚÚ]\Ý

NÂˆ]XY[™HHÝŽ[YNŽ’[œÝ[Ž››ÝÊ
H
ÈÝŽ[YNŽ‘\˜][ÛŽŽ™œ›ÛWÜÙXÜÊJNÂˆÚ[H\š[\˜Ú[™ÙWÚ[\ÜÝÛÜšÙ\‹š\×ÜÛÛYJ
HÂˆ\ÜÙ\JˆÝŽ[YNŽ’[œÝ[Ž››ÝÊ
HXY[™Kˆ‘Ü˜\SRHÛÜšÙ\ˆÛÛ\]\È‚ˆ
NÂˆÝŽ™XYŽœÛY\
ÝŽ[YNŽ‘\˜][ÛŽŽ™œ›ÛWÛZ[\ÊŠJNÂˆ™[™\—ÚXY\Ü×Ø\Ùœ˜[YJ	˜ÛÛ^	›]]\	›]]œ˜[YKKŒ™XÎŽ›™]Ê
JNÂˆBˆ\ÜÙ\J\œÝ]\Ë˜ÛÛZ[œÊ‘ÔTSSTÔ•TÐÐT‘QŠJNÂˆ\ÜÙ\Û™HJ\˜Ø\ÙK˜XÝ]™WØÚ\ÚYÜšYÚ[˜[ØÚ\ÚY
NÂˆ\ÜÙ\Jˆ\˜Ø\ÙBˆ˜Ú\ÝXœÂˆš]\Š
Bˆ˜[žJÚ\Ú\šYOHÜšYÚ[˜[ØÚ\ÚY
Bˆ
NÂˆ\ÜÙ\J\˜Ø\ÙK™[]Y\Ëš\×Ù[\J
JNÂˆÝŽ™œÎŽœ™[[Ý™WÙ\—Ø[
	ÛÜš×Ù\ŠK™^XÝ
œ™[[Ý™H\ÛÛ]Y[\Ü\™XÝÜžHŠNÂˆB‚ˆÖÝ\ÝBˆ›ˆ\ÚÝÜÙ[[Z]YÚ[\ÜÜ[œ×Ú[—ÝÛÜšÙ\—Ø[™ÚÙY\×ØØ\ÙWÝ[[ØXØÙ\Y

HÂˆ]ÛÜš×Ù\ˆHÝŽ™[ŽŽ[\Ù\Š
Kš›Ú[Š›Ü›X]Jˆ˜\˜Ú[›ÝX›ÛÚËY[[Z]Y]ZK]ÛÜšÙ\‹^ßH‹ˆ]ZYŽ›™]×Ý

Bˆ
JNÂˆÝŽ™œÎŽ˜Ü™X]WÙ\Š	ÛÜš×Ù\ŠK™^XÝ
˜Ü™X]H\ÛÛ]Y[\Ü\™XÝÜžHŠNÂˆ]ÜÝ—Ü]HÛÜš×Ù\‹š›Ú[ŠœÛX[˜ÜÝˆŠNÂˆÝŽ™œÎŽÜš]Jˆ	˜ÜÝ—Ü]ˆœÛÝ\˜ÙK\™Ù]™[][ÛœÚ\”PH[KPH™]KSPRSˆ‹ˆ
Bˆ™^XÝ
Üš]H[\Üš^\™HŠNÂ‚ˆ]XZÙWØ\HÂˆ]]]\Bˆ\Ž˜]]ÛX][Û—ØÛÛ^
Ý\\ŽŽ™[[×ØØ\ÙJ
K‹Ý\Ù[[Z]Y]ZK]ÛÜšÙ\‹˜Ø\ÙKšœÛÛˆŠNÂˆ\˜˜XÚÙÜ›Ý[™Ú[\Ü×Ù[˜X›YHYNÂˆ\š[\ÜÜ]HÜÝ—Ü]×ÜÝš[™×ÛÜÜÞJ
Kš[×ÛÝÛ™Y

NÂˆ\š[\ÜÚ[×Û™]×ØÚ\HYNÂˆ\ˆNÂˆ]ÛÛ^HYÝZNŽÛÛ^Ž™Y˜][

NÂˆ]]]œ˜[YHHYœ˜[YNŽ‘œ˜[YNŽ—Û™]×ÚÚ]\Ý

NÂ‚ˆ]]]\HXZÙWØ\

NÂˆ]ÜšYÚ[˜[ØÚ\ÚYH\˜Ø\ÙK˜XÝ]™WØÚ\ÚYÂˆ\š[\ÜÙ[[Z]Y

NÂˆ\ÜÙ\J\™[[Z]YÚ[\ÜÝÛÜšÙ\‹š\×ÜÛÛYJ
JNÂˆ\ÜÙ\J\œÝ]\Ë˜ÛÛZ[œÊ’STÔ••S“’S‘ÈŠJNÂˆ\ÜÙ\Ù\HJ\˜Ø\ÙK˜XÝ]™WØÚ\ÚYÜšYÚ[˜[ØÚ\ÚY
NÂˆ]XY[™HHÝŽ[YNŽ’[œÝ[Ž››ÝÊ
H
ÈÝŽ[YNŽ‘\˜][ÛŽŽ™œ›ÛWÜÙXÜÊJNÂˆ]]][YHHŒÂˆÚ[H\™[[Z]YÚ[\ÜÝÛÜšÙ\‹š\×ÜÛÛYJ
HÂˆ\ÜÙ\JˆÝŽ[YNŽ’[œÝ[Ž››ÝÊ
HXY[™KˆÔÕˆ[\ÜÛÜšÙ\ˆÛÛ\]\È‚ˆ
NÂˆÝŽ™XYŽœÛY\
ÝŽ[YNŽ‘\˜][ÛŽŽ™œ›ÛWÛZ[\ÊŠJNÂˆ[YH
ÏHKŒÈŒŒÂˆ™[™\—ÚXY\Ü×Ø\Ùœ˜[YJ	˜ÛÛ^	›]]\	›]]œ˜[YK[YK™XÎŽ›™]Ê
JNÂˆBˆ\ÜÙ\Û™HJ\˜Ø\ÙK˜XÝ]™WØÚ\ÚYÜšYÚ[˜[ØÚ\ÚY
NÂˆ\ÜÙ\Ù\HJ\˜Ø\ÙK™[]Y\Ë›[Š
KŠNÂˆ\ÜÙ\Ù\HJ\˜Ø\ÙK›[šÜË›[Š
KJNÂˆ\ÜÙ\Jˆ\œÝ]\Ë˜ÛÛZ[œÊŒH‘UÈŠKˆ[™^XÝY[\ÜÝ]\ÎˆßH‹ˆ\œÝ]\Âˆ
NÂ‚ˆ]]]Ý[WØ\HXZÙWØ\

NÂˆ][\ÜYÙœ›ÛWØÚ\ÚYHÝ[WØ\˜Ø\ÙK˜XÝ]™WØÚ\ÚYÂˆÝ[WØ\š[\ÜÙ[[Z]Y

NÂˆÝ[WØ\˜Ü™X]WØÚ\
˜[ÙJNÂˆ[YHHŒÂˆ]XY[™HHÝŽ[YNŽ’[œÝ[Ž››ÝÊ
H
ÈÝŽ[YNŽ‘\˜][ÛŽŽ™œ›ÛWÜÙXÜÊJNÂˆÚ[HÝ[WØ\™[[Z]YÚ[\ÜÝÛÜšÙ\‹š\×ÜÛÛYJ
HÂˆ\ÜÙ\JˆÝŽ[YNŽ’[œÝ[Ž››ÝÊ
HXY[™KˆœÝ[HÔÕˆÛÜšÙ\ˆÛÛ\]\È‚ˆ
NÂˆÝŽ™XYŽœÛY\
ÝŽ[YNŽ‘\˜][ÛŽŽ™œ›ÛWÛZ[\ÊŠJNÂˆ[YH
ÏHKŒÈŒŒÂˆ™[™\—ÚXY\Ü×Ø\Ùœ˜[YJ	˜ÛÛ^	›]]Ý[WØ\	›]]œ˜[YK[YK™XÎŽ›™]Ê
JNÂˆBˆ\ÜÙ\JÝ[WØ\œÝ]\Ë˜ÛÛZ[œÊÔÕ‹ÕÕˆSTÔ•TÐÐT‘QŠJNÂˆ\ÜÙ\Û™HJÝ[WØ\˜Ø\ÙK˜XÝ]™WØÚ\ÚY[\ÜYÙœ›ÛWØÚ\ÚY
NÂˆ\ÜÙ\JÝ[WØ\˜Ø\ÙK™[]Y\Ëš\×Ù[\J
JNÂˆ\ÜÙ\JÝ[WØ\˜Ø\ÙK›[šÜËš\×Ù[\J
JNÂ‚ˆ]]]™]š\Ú[Û—Ø\HXZÙWØ\

NÂˆ]™]š\Ú[Û—ØÚ\ÚYH™]š\Ú[Û—Ø\˜Ø\ÙK˜XÝ]™WØÚ\ÚYÂˆ]™]š\Ú[Û—Ù[]WØÛÝ[H™]š\Ú[Û—Ø\˜Ø\ÙK™[]Y\Ë›[Š
NÂˆ]™]š\Ú[Û—Û[š×ØÛÝ[H™]š\Ú[Û—Ø\˜Ø\ÙK›[šÜË›[Š
NÂˆ™]š\Ú[Û—Ø\š[\ÜÙ[[Z]Y

NÂˆ™]š\Ú[Û—Ø\š[˜[Y]WÛ™]ÛÜš×ÙÜ›Ý\Ê
NÂˆ[YHHŒÂˆ]XY[™HHÝŽ[YNŽ’[œÝ[Ž››ÝÊ
H
ÈÝŽ[YNŽ‘\˜][ÛŽŽ™œ›ÛWÜÙXÜÊJNÂˆÚ[H™]š\Ú[Û—Ø\™[[Z]YÚ[\ÜÝÛÜšÙ\‹š\×ÜÛÛYJ
HÂˆ\ÜÙ\JˆÝŽ[YNŽ’[œÝ[Ž››ÝÊ
HXY[™Kˆœ™]š\Ú[Û‹\Ý[HÔÕˆÛÜšÙ\ˆÛÛ\]\È‚ˆ
NÂˆÝŽ™XYŽœÛY\
ÝŽ[YNŽ‘\˜][ÛŽŽ™œ›ÛWÛZ[\ÊŠJNÂˆ[YH
ÏHKŒÈŒŒÂˆ™[™\—ÚXY\Ü×Ø\Ùœ˜[YJ	˜ÛÛ^	›]]™]š\Ú[Û—Ø\	›]]œ˜[YK[YK™XÎŽ›™]Ê
JNÂˆBˆ\ÜÙ\J™]š\Ú[Û—Ø\œÝ]\Ë˜ÛÛZ[œÊÒT•UHÒS‘ÑQŠJNÂˆ\ÜÙ\Ù\HJ™]š\Ú[Û—Ø\˜Ø\ÙK˜XÝ]™WØÚ\ÚY™]š\Ú[Û—ØÚ\ÚY
NÂˆ\ÜÙ\Ù\HJ™]š\Ú[Û—Ø\˜Ø\ÙK™[]Y\Ë›[Š
K™]š\Ú[Û—Ù[]WØÛÝ[
NÂˆ\ÜÙ\Ù\HJ™]š\Ú[Û—Ø\˜Ø\ÙK›[šÜË›[Š
K™]š\Ú[Û—Û[š×ØÛÝ[
NÂ‚ˆ]]]Ø\ÙWÜ]Ø\HXZÙWØ\

NÂˆ]ÜšYÚ[˜[ØØ\ÙWÜ]HØ\ÙWÜ]Ø\˜Ø\ÙWÜ]˜ÛÛ™J
NÂˆ]Ø\ÙWÜ]Û[š×ØÛÝ[HØ\ÙWÜ]Ø\˜Ø\ÙK›[šÜË›[Š
NÂˆØ\ÙWÜ]Ø\š[\ÜÙ[[Z]Y

NÂˆØ\ÙWÜ]Ø\˜Ø\ÙWÜ]H‹Ý\Ø[›Ý\‹XØ\ÙK˜Ø\ÙKšœÛÛˆ‹š[Ê
NÂˆ[YHHŒÂˆ]XY[™HHÝŽ[YNŽ’[œÝ[Ž››ÝÊ
H
ÈÝŽ[YNŽ‘\˜][ÛŽŽ™œ›ÛWÜÙXÜÊJNÂˆÚ[HØ\ÙWÜ]Ø\™[[Z]YÚ[\ÜÝÛÜšÙ\‹š\×ÜÛÛYJ
HÂˆ\ÜÙ\JˆÝŽ[YNŽ’[œÝ[Ž››ÝÊ
HXY[™Kˆ˜Ø\ÙK\Ý[HÔÕˆÛÜšÙ\ˆÛÛ\]\È‚ˆ
NÂˆÝŽ™XYŽœÛY\
ÝŽ[YNŽ‘\˜][ÛŽŽ™œ›ÛWÛZ[\ÊŠJNÂˆ[YH
ÏHKŒÈŒŒÂˆ™[™\—ÚXY\Ü×Ø\Ùœ˜[YJ	˜ÛÛ^	›]]Ø\ÙWÜ]Ø\	›]]œ˜[YK[YK™XÎŽ›™]Ê
JNÂˆBˆ\ÜÙ\JØ\ÙWÜ]Ø\œÝ]\Ë˜ÛÛZ[œÊÐTÑHÔˆÒT•ÒS‘ÑQŠJNÂˆ\ÜÙ\Û™HJØ\ÙWÜ]Ø\˜Ø\ÙWÜ]ÜšYÚ[˜[ØØ\ÙWÜ]
NÂˆ\ÜÙ\Ù\HJØ\ÙWÜ]Ø\˜Ø\ÙK›[šÜË›[Š
KØ\ÙWÜ]Û[š×ØÛÝ[
NÂˆÝŽ™œÎŽœ™[[Ý™WÙ\—Ø[
	ÛÜš×Ù\ŠK™^XÝ
œ™[[Ý™H\ÛÛ]Y[\Ü\™XÝÜžHŠNÂˆB‚ˆÖÝ\ÝBˆ›ˆ[\˜Ú[™ÙWÛX]\šX[^˜][Û—Ü[œ×Ú[—ÝÛÜšÙ\—Ø[™ÚÙY\×ØØ\ÙWÝ[[ØXØÙ\Y

HÂˆ]ÜšYÚ[˜[HÝ\\ŽŽ™[[×ØØ\ÙJ
NÂˆ]ÜšYÚ[˜[Ù[]WØÛÝ[HÜšYÚ[˜[™[]Y\Ë›[Š
NÂˆ]ÜšYÚ[˜[Û[š×ØÛÝ[HÜšYÚ[˜[›[šÜË›[Š
NÂˆ]]]\H\Ž˜]]ÛX][Û—ØÛÛ^
ÜšYÚ[˜[‹Ý\Ú[\˜Ú[™ÙK]ÛÜšÙ\‹˜Ø\ÙKšœÛÛˆŠNÂˆ\˜˜XÚÙÜ›Ý[™Ú[\Ü×Ù[˜X›YHYNÂˆ]^[ØYHÝ\\ŽŽ’[\˜Ú[™ÙR[\Ü^[ØYÂˆÜÝ—Øž]\ÎˆˆœÛÝ\˜ÙK\™Ù]™[][ÛœÚ\’[\˜Ú[™ÙH[K[\˜Ú[™ÙH™]KSPRSˆ‚ˆ×Ý™XÊ
KˆÛÝ\˜ÙWØØ][ÙÜÎˆ™XÎŽ›™]Ê
KˆÚ\ÛX™[Îˆ™XÎŽ›™]Ê
Kˆ\×ØÚ\Ú][\ÎˆYKˆÚ\Ý]NˆÛÛYJ’[\˜Ú[™ÙHÛÜšÙ\ˆš^\™H‹š[Ê
JKˆNÂ‚ˆ\š[\ÜÚ[\˜Ú[™ÙWÜ^[ØY
^[ØY‘ÔTSŠNÂˆ\ÜÙ\J\™[[Z]YÚ[\ÜÜÛ˜\ÚÝš\×ÜÛÛYJ
JNÂˆ\ÜÙ\Ù\HJ\˜Ø\ÙK™[]Y\Ë›[Š
KÜšYÚ[˜[Ù[]WØÛÝ[
NÂˆ\ÜÙ\Ù\HJ\˜Ø\ÙK›[šÜË›[Š
KÜšYÚ[˜[Û[š×ØÛÝ[
NÂˆ\ÜÙ\J\œÝ]\Ë˜ÛÛZ[œÊ’STÔ••S“’S‘ÈŠJNÂ‚ˆ]ÛÛ^HYÝZNŽÛÛ^Ž™Y˜][

NÂˆ]]]œ˜[YHHYœ˜[YNŽ‘œ˜[YNŽ—Û™]×ÚÚ]\Ý

NÂˆ]XY[™HHÝŽ[YNŽ’[œÝ[Ž››ÝÊ
H
ÈÝŽ[YNŽ‘\˜][ÛŽŽ™œ›ÛWÜÙXÜÊJNÂˆÚ[H\™[[Z]YÚ[\ÜÜÛ˜\ÚÝš\×ÜÛÛYJ
H\™[[Z]YÚ[\ÜÝÛÜšÙ\‹š\×ÜÛÛYJ
HÂˆ\ÜÙ\JˆÝŽ[YNŽ’[œÝ[Ž››ÝÊ
HXY[™Kˆš[\˜Ú[™ÙHX]\šX[^˜][ÛˆÛÜšÙ\ˆÛÛ\]\È‚ˆ
NÂˆÝŽ™XYŽœÛY\
ÝŽ[YNŽ‘\˜][ÛŽŽ™œ›ÛWÛZ[\ÊŠJNÂˆ™[™\—ÚXY\Ü×Ø\Ùœ˜[YJ	˜ÛÛ^	›]]\	›]]œ˜[YKKŒ™XÎŽ›™]Ê
JNÂˆBˆ\ÜÙ\J\œÝ]\ËœÝ\×ÝÚ]
‘ÔTSSTÔ•0­ÈŠJNÂˆ\ÜÙ\Ù\HJ\˜Ø\ÙK›[šÜË›[Š
KÜšYÚ[˜[Û[š×ØÛÝ[
ÈJNÂˆ\ÜÙ\Jˆ\˜Ø\ÙBˆ™[]Y\Âˆš]\Š
Bˆ˜[žJ[]_[]K›˜[YHOH’[\˜Ú[™ÙH[HŠBˆ
NÂˆ\ÜÙ\Jˆ\˜Ø\ÙBˆ™[]Y\Âˆš]\Š
Bˆ˜[žJ[]_[]K›˜[YHOH’[\˜Ú[™ÙH™]HŠBˆ
NÂˆ\ÜÙ\J\œÝ]\Ë˜ÛÛZ[œÊŒH‘UÈŠJNÂˆB‚ˆÖÝ\ÝBˆ›ˆ^\Ý[™×ØÚ\Ú[\ÜÜÛ˜\ÚÝ×ÛÝ™\—Û][\WÙœ˜[Y\×Ø™Y›Ü™WÝÛÜšÙ\—ÜÝ\

HÂˆ]ÛÜš×Ù\ˆBˆÝŽ™[ŽŽ[\Ù\Š
Kš›Ú[Š›Ü›X]J˜\˜Ú[›ÝX›ÛÚË[Y\™ÙK\Û˜\ÚÝ^ßH‹]ZYŽ›™]×Ý

JJNÂˆÝŽ™œÎŽ˜Ü™X]WÙ\Š	ÛÜš×Ù\ŠK™^XÝ
˜Ü™X]HY\™ÙHÛ˜\ÚÝ\™XÝÜžHŠNÂˆ]ÜÝ—Ü]HÛÜš×Ù\‹š›Ú[Š›Y\™ÙK˜ÜÝˆŠNÂˆÝŽ™œÎŽÜš]Jˆ	˜ÜÝ—Ü]ˆœÛÝ\˜ÙK\™Ù]™[][ÛœÚ\”Û˜\ÚÝ[KÛ˜\ÚÝ™]KSPRSˆ‹ˆ
Bˆ™^XÝ
Üš]HY\™ÙH[\Üš^\™HŠNÂˆ]]]Ø\ÙHHÝ\\ŽŽ™[[×ØØ\ÙJ
NÂˆ][\]HHØ\ÙK™[]Y\ÖÌK˜ÛÛ™J
NÂˆØ\ÙK™[]Y\Ë™^[™

‹WÌ
K›X\
[™^Ý\\ŽŽ‘[]HÂˆYˆ]ZYŽ™œ›ÛWÝLLŽ
ÌÌÌ
È[™^\ÈLLŽ
Kˆ˜[YNˆ›Ü›X]J”Û˜\ÚÝ[]HÚ[™^ŒHŠKˆ‹[\]K˜ÛÛ™J
BˆJJNÂˆ]ÜšYÚ[˜[Ù[]WØÛÝ[HØ\ÙK™[]Y\Ë›[Š
NÂˆ]ÜšYÚ[˜[Û[š×ØÛÝ[HØ\ÙK›[šÜË›[Š
NÂˆ]]]\H\Ž˜]]ÛX][Û—ØÛÛ^
Ø\ÙK‹Ý\ÛY\™ÙK\Û˜\ÚÝ˜Ø\ÙKšœÛÛˆŠNÂˆ\˜˜XÚÙÜ›Ý[™Ú[\Ü×Ù[˜X›YHYNÂˆ\š[\ÜÜ]HÜÝ—Ü]×ÜÝš[™×ÛÜÜÞJ
Kš[×ÛÝÛ™Y

NÂˆ\š[\ÜÚ[×Û™]×ØÚ\H˜[ÙNÂˆ\œYÙHHÝ\\ŽŽ•ÛÜšÜÜXÙTYÙNŽ‘]NÂˆ\™]WÛ[ÙHHÝ\\ŽŽ‘]S[ÙNŽ]]ÛX][ÛŽÂˆ\š[\ÜÙ[[Z]Y

NÂˆ\ÜÙ\J\™[[Z]YÚ[\ÜÜÛ˜\ÚÝš\×ÜÛÛYJ
JNÂˆ\ÜÙ\J\™[[Z]YÚ[\ÜÝÛÜšÙ\‹š\×Û›Û™J
JNÂˆ\ÜÙ\Ù\HJ\˜Ø\ÙK™[]Y\Ë›[Š
KÜšYÚ[˜[Ù[]WØÛÝ[
NÂˆ\ÜÙ\Ù\HJ\˜Ø\ÙK›[šÜË›[Š
KÜšYÚ[˜[Û[š×ØÛÝ[
NÂ‚ˆ]ÛÛ^HYÝZNŽÛÛ^Ž™Y˜][

NÂˆ]]]Û˜\ÚÝÙœ˜[Y\ÈHÂˆÚ[H\™[[Z]YÚ[\ÜÜÛ˜\ÚÝš\×ÜÛÛYJ
HÂˆ\œ™\\™WÙ[[Z]YÚ[\ÜÜÛ˜\ÚÝÙœ˜[YJ	˜ÛÛ^
NÂˆÛ˜\ÚÝÙœ˜[Y\È
ÏHNÂˆ\ÜÙ\JˆÛ˜\ÚÝÙœ˜[Y\ÈŒˆœÛ˜\ÚÝÛÜH›ÙÜ™\ÜÙ\È[ˆ›Ý[™Y˜]Ú\È‚ˆ
NÂˆBˆ\ÜÙ\JˆÛ˜\ÚÝÙœ˜[Y\ÈˆKˆœÛ˜\ÚÝ\ÈÜ]XÜ›ÜÜÈ\]Hœ˜[Y\È‚ˆ
NÂˆ\ÜÙ\J\™[[Z]YÚ[\ÜÝÛÜšÙ\‹š\×ÜÛÛYJ
JNÂˆ\ÜÙ\Ù\HJ\˜Ø\ÙK™[]Y\Ë›[Š
KÜšYÚ[˜[Ù[]WØÛÝ[
NÂˆ\ÜÙ\Ù\HJ\˜Ø\ÙK›[šÜË›[Š
KÜšYÚ[˜[Û[š×ØÛÝ[
NÂ‚ˆ]XY[™HHÝŽ[YNŽ’[œÝ[Ž››ÝÊ
H
ÈÝŽ[YNŽ‘\˜][ÛŽŽ™œ›ÛWÜÙXÜÊL
NÂˆÛÜÂˆ\ÜÙ\JˆÝŽ[YNŽ’[œÝ[Ž››ÝÊ
HXY[™Kˆ›Y\™ÙHÛÜšÙ\ˆÛÛ\]\È‚ˆ
NÂˆ]™XÙZ]™YH\ˆ™[[Z]YÚ[\ÜÝÛÜšÙ\‚ˆ˜\×Ü™YŠ
Bˆ™^XÝ
›Y\™ÙHÛÜšÙ\ˆ™[XZ[œÈXÝ]™HŠBˆžWÜ™XÝŠ
NÂˆX]Ú™XÙZ]™YÂˆÚÊÛÛ\][ÛŠHOˆÂˆ\™[[Z]YÚ[\ÜÝÛÜšÙ\ˆH›Û™NÂˆ\™[[Z]YÚ[\ÜØØ[˜Ù[H›Û™NÂˆ\™[[Z]YÚ[\ÜÜ›ÙÜ™\ÜÈH›Û™NÂˆ\˜ÛÛ\]WÙ[[Z]YÚ[\Ü
ÛÛ\][ÛŠNÂˆœ™XZÎÂˆBˆ\œŠÝŽœÞ[˜ÎŽ›\ØÎŽ•žT™XÝ‘\œ›ÜŽŽ‘[\JHOˆÂˆÝŽ™XYŽœÛY\
ÝŽ[YNŽ‘\˜][ÛŽŽ™œ›ÛWÛZ[\ÊŠJNÂˆBˆ\œŠ\œ›ÜŠHOˆ[šXÈJ›Y\™ÙHÛÜšÙ\ˆ™XÙZ]™H˜Z[YˆÙ\œ›ÜŸHŠKˆBˆBˆ\ÜÙ\Ù\HJ\˜Ø\ÙK™[]Y\Ë›[Š
KÜšYÚ[˜[Ù[]WØÛÝ[
ÈŠNÂˆ\ÜÙ\Ù\HJ\˜Ø\ÙK›[šÜË›[Š
KÜšYÚ[˜[Û[š×ØÛÝ[
ÈJNÂˆ\ÜÙ\J\œÝ]\ËœÝ\×ÝÚ]
ÔÕˆSTÔ•0­ÈŠJNÂˆÝŽ™œÎŽœ™[[Ý™WÙ\—Ø[
	ÛÜš×Ù\ŠK™^XÝ
œ™[[Ý™HY\™ÙHÛ˜\ÚÝ\™XÝÜžHŠNÂˆB‚ˆÖÝ\ÝBˆ›ˆ^\Ý[™×ØÚ\ÜÛ˜\ÚÝØØ[˜Ù[Ø[™ÙÜ˜\ØÚ[™ÙWÚÙY\ÝWØØ\ÙWÝ[˜Ú[™ÙY

HÂˆ]ÛÜš×Ù\ˆHÝŽ™[ŽŽ[\Ù\Š
Kš›Ú[Š›Ü›X]Jˆ˜\˜Ú[›ÝX›ÛÚË[Y\™ÙK\Û˜\ÚÝXØ[˜Ù[^ßH‹ˆ]ZYŽ›™]×Ý

Bˆ
JNÂˆÝŽ™œÎŽ˜Ü™X]WÙ\Š	ÛÜš×Ù\ŠK™^XÝ
˜Ü™X]HÛ˜\ÚÝØ[˜Ù[][Ûˆ\™XÝÜžHŠNÂˆ]ÜÝ—Ü]HÛÜš×Ù\‹š›Ú[Š›Y\™ÙK˜ÜÝˆŠNÂˆÝŽ™œÎŽÜš]Jˆ	˜ÜÝ—Ü]ˆœÛÝ\˜ÙK\™Ù]™[][ÛœÚ\Ø[˜Ù[[KØ[˜Ù[™]KSPRSˆ‹ˆ
Bˆ™^XÝ
Üš]HØ[˜Ù[][Ûˆš^\™HŠNÂˆ]]]Ø[˜Ù[YBˆ\Ž˜]]ÛX][Û—ØÛÛ^
Ý\\ŽŽ™[[×ØØ\ÙJ
K‹Ý\ÜÛ˜\ÚÝXØ[˜Ù[˜Ø\ÙKšœÛÛˆŠNÂˆØ[˜Ù[Y˜˜XÚÙÜ›Ý[™Ú[\Ü×Ù[˜X›YHYNÂˆØ[˜Ù[Yš[\ÜÜ]HÜÝ—Ü]×ÜÝš[™×ÛÜÜÞJ
Kš[×ÛÝÛ™Y

NÂˆØ[˜Ù[Yš[\ÜÙ[[Z]Y

NÂˆ\ÜÙ\JØ[˜Ù[Y™[[Z]YÚ[\ÜÜÛ˜\ÚÝš\×ÜÛÛYJ
JNÂˆ]ÜšYÚ[˜[Ù[]WØÛÝ[HØ[˜Ù[Y˜Ø\ÙK™[]Y\Ë›[Š
NÂˆ]ÜšYÚ[˜[Û[š×ØÛÝ[HØ[˜Ù[Y˜Ø\ÙK›[šÜË›[Š
NÂˆØ[˜Ù[Yˆ™[[Z]YÚ[\ÜØØ[˜Ù[ˆ˜\×Ü™YŠ
Bˆ™^XÝ
œÛ˜\ÚÝØ[˜Ù[][ÛˆÝ]HŠBˆœÝÜ™JYKÝ\\ŽŽ“Ü™\š[™ÎŽ”™[^Y
NÂˆØ[˜Ù[Yœ™\\™WÙ[[Z]YÚ[\ÜÜÛ˜\ÚÝÙœ˜[YJ	™YÝZNŽÛÛ^Ž™Y˜][

JNÂˆ\ÜÙ\JØ[˜Ù[Y™[[Z]YÚ[\ÜÜÛ˜\ÚÝš\×Û›Û™J
JNÂˆ\ÜÙ\JØ[˜Ù[Y™[[Z]YÚ[\ÜÝÛÜšÙ\‹š\×Û›Û™J
JNÂˆ\ÜÙ\Ù\HJØ[˜Ù[Y˜Ø\ÙK™[]Y\Ë›[Š
KÜšYÚ[˜[Ù[]WØÛÝ[
NÂˆ\ÜÙ\Ù\HJØ[˜Ù[Y˜Ø\ÙK›[šÜË›[Š
KÜšYÚ[˜[Û[š×ØÛÝ[
NÂˆ\ÜÙ\JØ[˜Ù[YœÝ]\Ë˜ÛÛZ[œÊÐSÑSQŠJNÂ‚ˆ]]]Ý[HBˆ\Ž˜]]ÛX][Û—ØÛÛ^
Ý\\ŽŽ™[[×ØØ\ÙJ
K‹Ý\ÜÛ˜\ÚÝ\Ý[K˜Ø\ÙKšœÛÛˆŠNÂˆÝ[K˜˜XÚÙÜ›Ý[™Ú[\Ü×Ù[˜X›YHYNÂˆÝ[Kš[\ÜÜ]HÜÝ—Ü]×ÜÝš[™×ÛÜÜÞJ
Kš[×ÛÝÛ™Y

NÂˆÝ[Kš[\ÜÙ[[Z]Y

NÂˆ\ÜÙ\JÝ[K™[[Z]YÚ[\ÜÜÛ˜\ÚÝš\×ÜÛÛYJ
JNÂˆ]ÜšYÚ[˜[Ù[]WØÛÝ[HÝ[K˜Ø\ÙK™[]Y\Ë›[Š
NÂˆ]ÜšYÚ[˜[Û[š×ØÛÝ[HÝ[K˜Ø\ÙK›[šÜË›[Š
NÂˆÝ[K›[ÜÝØÛÛ›™XÝYÙÜ˜\Ü™]š\Ú[ÛˆHÝ[K›[ÜÝØÛÛ›™XÝYÙÜ˜\Ü™]š\Ú[Û‹Ü˜\[™×ØY
JNÂˆÝ[Kœ™\\™WÙ[[Z]YÚ[\ÜÜÛ˜\ÚÝÙœ˜[YJ	™YÝZNŽÛÛ^Ž™Y˜][

JNÂˆ\ÜÙ\JÝ[K™[[Z]YÚ[\ÜÜÛ˜\ÚÝš\×Û›Û™J
JNÂˆ\ÜÙ\JÝ[K™[[Z]YÚ[\ÜÝÛÜšÙ\‹š\×Û›Û™J
JNÂˆ\ÜÙ\Ù\HJÝ[K˜Ø\ÙK™[]Y\Ë›[Š
KÜšYÚ[˜[Ù[]WØÛÝ[
NÂˆ\ÜÙ\Ù\HJÝ[K˜Ø\ÙK›[šÜË›[Š
KÜšYÚ[˜[Û[š×ØÛÝ[
NÂˆ\ÜÙ\JÝ[KœÝ]\Ë˜ÛÛZ[œÊ‘TÐÐT‘QŠJNÂˆÝŽ™œÎŽœ™[[Ý™WÙ\—Ø[
	ÛÜš×Ù\ŠK™^XÝ
œ™[[Ý™HÛ˜\ÚÝØ[˜Ù[][Ûˆ\™XÝÜžHŠNÂˆB‚ˆÖÝ\ÝBˆÖÚYÛ›Ü™HH›ÜZ[ˆ^\Ý[™ËXÚ\Û˜\ÚÝ[™Y\™ÙHØØ[HXØÙ\[˜ÙH—Bˆ›ˆ^\Ý[™×ØÚ\Ú[\ÜÜÛ˜\ÚÝ×ÍL×Ù[]Y\×Ø[™ÍL×Û[šÜ×Ú[—Ø›Ý[™YÜÝ\Ê
HÂˆ]ÛÜš×Ù\ˆHÝŽ™[ŽŽ[\Ù\Š
Kš›Ú[Š›Ü›X]Jˆ˜\˜Ú[›ÝX›ÛÚË[Y\™ÙK\Û˜\ÚÝ\ØØ[K^ßH‹ˆ]ZYŽ›™]×Ý

Bˆ
JNÂˆÝŽ™œÎŽ˜Ü™X]WÙ\Š	ÛÜš×Ù\ŠK™^XÝ
˜Ü™X]HØØ[H\™XÝÜžHŠNÂˆ]ÜÝ—Ü]HÛÜš×Ù\‹š›Ú[Š›Y\™ÙK˜ÜÝˆŠNÂˆÝŽ™œÎŽÜš]Jˆ	˜ÜÝ—Ü]ˆœÛÝ\˜ÙK\™Ù]™[][ÛœÚ\‘š[HÜ[ˆPH[]Hš[HÜ[ˆPH[]HKQT‘ÑHPWˆ‹ˆ
Bˆ™^XÝ
Üš]HØØ[HY\™ÙHÔÕˆŠNÂˆ]]]\H\Ž˜]]ÛX][Û—ØÛÛ^
ˆÞ[]X×ÌL×Ù[]WÌ[WÛ[š×ØØ\ÙJ
Kˆ‹Ý\ÛY\™ÙK\Û˜\ÚÝ\ØØ[K˜Ø\ÙKšœÛÛˆ‹ˆ
NÂˆ\˜Ø\ÙK™[]Y\Ë[˜Ø]JLÌ
NÂˆ\˜Ø\ÙK›[šÜË[˜Ø]JLÌ
NÂˆ\˜˜XÚÙÜ›Ý[™Ú[\Ü×Ù[˜X›YHYNÂˆ\š[\ÜÜ]HÜÝ—Ü]×ÜÝš[™×ÛÜÜÞJ
Kš[×ÛÝÛ™Y

NÂˆ\š[\ÜÚ[×Û™]×ØÚ\H˜[ÙNÂˆ][š]X[Ù[]Y\ÈH\˜Ø\ÙK™[]Y\Ë›[Š
NÂˆ][š]X[Û[šÜÈH\˜Ø\ÙK›[šÜË›[Š
NÂˆ\š[\ÜÙ[[Z]Y

NÂˆ]ÛÛ^HYÝZNŽÛÛ^Ž™Y˜][

NÂˆ]]]œ˜[YHHYœ˜[YNŽ‘œ˜[YNŽ—Û™]×ÚÚ]\Ý

NÂˆ]Ý\YHÝŽ[YNŽ’[œÝ[Ž››ÝÊ
NÂˆ]]]X^ÝZWÙœ˜[YWÛ\ÈHŒÂˆ]]][YHHŒÂˆ]]]Û˜\ÚÝÜÝ\ÈH\Ú^™NÂˆÚ[H\™[[Z]YÚ[\ÜÜÛ˜\ÚÝš\×ÜÛÛYJ
HÂˆ[YH
ÏHKŒÈŒŒÂˆ]œ˜[YWÜÝ\YHÝŽ[YNŽ’[œÝ[Ž››ÝÊ
NÂˆ™[™\—ÚXY\Ü×Ø\Ùœ˜[YJ	˜ÛÛ^	›]]\	›]]œ˜[YK[YK™XÎŽ›™]Ê
JNÂˆX^ÝZWÙœ˜[YWÛ\ÈHX^ÝZWÙœ˜[YWÛ\Ë›X^
œ˜[YWÜÝ\Y™[\ÙY

K˜\×ÜÙXÜ×Ù

H
ˆWÌŒ
NÂˆÛ˜\ÚÝÜÝ\È
ÏHNÂˆBˆ\ÜÙ\JÛ˜\ÚÝÜÝ\ÈˆJNÂˆ\ÜÙ\Ù\HJ\˜Ø\ÙK™[]Y\Ë›[Š
K[š]X[Ù[]Y\ÊNÂˆ\ÜÙ\Ù\HJ\˜Ø\ÙK›[šÜË›[Š
K[š]X[Û[šÜÊNÂˆ]ÛÛ\][ÛˆH\ˆ™[[Z]YÚ[\ÜÝÛÜšÙ\‚ˆ˜\×Ü™YŠ
Bˆ™^XÝ
›Y\™ÙHX]\šX[^˜][ÛˆÛÜšÙ\ˆÝ\ÈŠBˆœ™XÝ—Ý[Y[Ý]
ÝŽ[YNŽ‘\˜][ÛŽŽ™œ›ÛWÜÙXÜÊÌ
JBˆ™^XÝ
›Y\™ÙHÛÜšÙ\ˆÛÛ\]\ÈŠNÂˆ\™[[Z]YÚ[\ÜÝÛÜšÙ\ˆH›Û™NÂˆ\˜ÛÛ\]WÙ[[Z]YÚ[\Ü
ÛÛ\][ÛŠNÂˆ\ÜÙ\Ù\HJ\˜Ø\ÙK™[]Y\Ë›[Š
K[š]X[Ù[]Y\ÊNÂˆ\ÜÙ\Ù\HJ\˜Ø\ÙK›[šÜË›[Š
K[š]X[Û[šÜÈ
ÈJNÂˆ\š[ˆJˆ‘VTÕS‘×ÐÒT•ÔÓTÒÕ[]Y\Ï^Ú[š]X[Ù[]Y\ßH[šÜÏ^Ú[š]X[Û[šÜßHYÙOPÚ\Û˜\ÚÝÜÝ\Ï^ÜÛ˜\ÚÝÜÝ\ßHX^ÚXY\Ü×ØÚ\Ùœ˜[YWÛ\Ï^ÛX^ÝZWÙœ˜[YWÛ\Î‹ŒßHÛ˜\ÚÝØ[™ÛY\™ÙWÛ\Ï^ßH‹ˆÝ\Y™[\ÙY

K˜\×ÛZ[\Ê
Bˆ
NÂˆÝŽ™œÎŽœ™[[Ý™WÙ\—Ø[
	ÛÜš×Ù\ŠK™^XÝ
œ™[[Ý™HØØ[H\™XÝÜžHŠNÂˆB‚ˆÖÝ\ÝBˆ›ˆ\ÚÝÜÙ[[Z]YÚ[\ÜØØ[˜Ù[ÚÙY\×Û\™ÙWØØ\ÙWÝ[˜Ú[™ÙY

HÂˆ\ÙHÝŽš[ÎŽ•Üš]H\ÈÎÂˆ]ÛÜš×Ù\ˆBˆÝŽ™[ŽŽ[\Ù\Š
Kš›Ú[Š›Ü›X]J˜\˜Ú[›ÝX›ÛÚËY[[Z]YXØ[˜Ù[^ßH‹]ZYŽ›™]×Ý

JJNÂˆÝŽ™œÎŽ˜Ü™X]WÙ\Š	ÛÜš×Ù\ŠK™^XÝ
˜Ü™X]H\ÛÛ]YØ[˜Ù[][Ûˆ\™XÝÜžHŠNÂˆ]ÜÝ—Ü]HÛÜš×Ù\‹š›Ú[Š›\™ÙK˜ÜÝˆŠNÂˆ]š[HHÝŽ™œÎŽ‘š[NŽ˜Ü™X]J	˜ÜÝ—Ü]
K™^XÝ
˜Ü™X]H\™ÙHÔÕˆš^\™HŠNÂˆ]]]Üš]\ˆHÝŽš[ÎŽY•Üš]\ŽŽ›™]Êš[JNÂˆÜš]\‚ˆÜš]WØ[
ˆœÛÝ\˜ÙK\™Ù]™[][ÛœÚ\ÛÛ›™XÝ[Û—ÚYˆŠBˆ™^XÝ
Üš]HÔÕˆXY\ˆŠNÂˆ›Üˆ[™^[ˆ‹LÌ\Ú^™HÂˆÜš][ˆJÜš]\‹Ø[˜Ù[[KØ[˜Ù[™]KSPRS™XÛÜ™^Ú[™^HŠBˆ™^XÝ
Üš]HÔÕˆ™[][ÛœÚ\ŠNÂˆBˆÜš]\‹™›\Ú

K™^XÝ
™›\Ú\™ÙHÔÕˆš^\™HŠNÂˆ]]]\Bˆ\Ž˜]]ÛX][Û—ØÛÛ^
Ý\\ŽŽ™[[×ØØ\ÙJ
K‹Ý\Ù[[Z]YXØ[˜Ù[˜Ø\ÙKšœÛÛˆŠNÂˆ\˜˜XÚÙÜ›Ý[™Ú[\Ü×Ù[˜X›YHYNÂˆ\š[\ÜÜ]HÜÝ—Ü]×ÜÝš[™×ÛÜÜÞJ
Kš[×ÛÝÛ™Y

NÂˆ\š[\ÜÚ[×Û™]×ØÚ\HYNÂˆ]Ú\ÚYH\˜Ø\ÙK˜XÝ]™WØÚ\ÚYÂˆ]ÜšYÚ[˜[Ù[]WØÛÝ[H\˜Ø\ÙK™[]Y\Ë›[Š
NÂˆ]ÜšYÚ[˜[Û[š×ØÛÝ[H\˜Ø\ÙK›[šÜË›[Š
NÂˆ\š[\ÜÙ[[Z]Y

NÂˆ]Ø[˜Ù[H\ˆ™[[Z]YÚ[\ÜØØ[˜Ù[ˆ˜\×Ü™YŠ
Bˆ™^XÝ
ÛÜšÙ\ˆ^ÜÙ\ÈØ[˜Ù[][ÛˆŠBˆ˜ÛÛ™J
NÂˆ]›ÙÜ™\ÜÈH\ˆ™[[Z]YÚ[\ÜÜ›ÙÜ™\ÜÂˆ˜\×Ü™YŠ
Bˆ™^XÝ
ÛÜšÙ\ˆ^ÜÙ\È›ÙÜ™\ÜÈŠBˆ˜ÛÛ™J
NÂˆ]ÛÛ^HYÝZNŽÛÛ^Ž™Y˜][

NÂˆ]]]œ˜[YHHYœ˜[YNŽ‘œ˜[YNŽ—Û™]×ÚÚ]\Ý

NÂˆ]XY[™HHÝŽ[YNŽ’[œÝ[Ž››ÝÊ
H
ÈÝŽ[YNŽ‘\˜][ÛŽŽ™œ›ÛWÜÙXÜÊL
NÂˆ]]][YHHŒÂˆ]]]Ú\\ÈBˆ™[™\—ÚXY\Ü×Ø\Ùœ˜[YJ	˜ÛÛ^	›]]\	›]]œ˜[YK[YK™XÎŽ›™]Ê
JNÂˆÚ[H›ÙÜ™\ÜË›ØY
Ý\\ŽŽ“Ü™\š[™ÎŽ”™[^Y
HLÌˆ	‰ˆ\™[[Z]YÚ[\ÜÝÛÜšÙ\‹š\×ÜÛÛYJ
BˆÂˆ\ÜÙ\JˆÝŽ[YNŽ’[œÝ[Ž››ÝÊ
HXY[™KˆÔÕˆ[\Ü™\ÜÈ›ÙÜ™\ÜÈ™Y›Ü™HØ[˜Ù[][Ûˆ‚ˆ
NÂˆÝŽ™XYŽœÛY\
ÝŽ[YNŽ‘\˜][ÛŽŽ™œ›ÛWÛZ[\ÊŠJNÂˆ[YH
ÏHKŒÈŒŒÂˆÚ\\ÈH™[™\—ÚXY\Ü×Ø\Ùœ˜[YJ	˜ÛÛ^	›]]\	›]]œ˜[YK[YK™XÎŽ›™]Ê
JNÂˆBˆ]›ÝÜ×Ø]ØØ[˜Ù[H›ÙÜ™\ÜË›ØY
Ý\\ŽŽ“Ü™\š[™ÎŽ”™[^Y
NÂˆ\ÜÙ\J›ÝÜ×Ø]ØØ[˜Ù[HLÌœ›ÙÜ™\ÜÈØ\ÈÜ›ÝÜ×Ø]ØØ[˜Ù[HŠNÂˆ\ÜÙ\Jˆ›ÝÜ×Ø]ØØ[˜Ù[LÌˆš[\ÜÛÛ\]Y™Y›Ü™HØ[˜Ù[][Ûˆ‚ˆ
NÂˆ\ÜÙ\Jš[™ÚXY\Ü×Ý^ÜÚ[
	œÚ\\ËØ[˜Ù[[\ÜŠKš\×ÜÛÛYJ
JNÂˆ]ØØ[˜Ù[ØÛXÚÙYHÛXÚ×ÚXY\Ü×Ýš\ÚX›WÝ^
ˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆ	›]][YKˆ	œÚ\\ËˆØ[˜Ù[[\Ü‹ˆ
NÂˆ\ÜÙ\JØ[˜Ù[›ØY
Ý\\ŽŽ“Ü™\š[™ÎŽ”™[^Y
JNÂˆÚ[H\™[[Z]YÚ[\ÜÝÛÜšÙ\‹š\×ÜÛÛYJ
HÂˆ\ÜÙ\JˆÝŽ[YNŽ’[œÝ[Ž››ÝÊ
HXY[™Kˆ˜Ø[˜Ù[Y[\Ü\ˆ^]È‚ˆ
NÂˆÝŽ™XYŽœÛY\
ÝŽ[YNŽ‘\˜][ÛŽŽ™œ›ÛWÛZ[\ÊŠJNÂˆ[YH
ÏHKŒÈŒŒÂˆ™[™\—ÚXY\Ü×Ø\Ùœ˜[YJ	˜ÛÛ^	›]]\	›]]œ˜[YK[YK™XÎŽ›™]Ê
JNÂˆBˆ\ÜÙ\J\œÝ]\Ë˜ÛÛZ[œÊ’STÔ•ÐSÑSQŠKžßH‹\œÝ]\ÊNÂˆ\ÜÙ\Ù\HJ\˜Ø\ÙK˜XÝ]™WØÚ\ÚYÚ\ÚY
NÂˆ\ÜÙ\Ù\HJ\˜Ø\ÙK™[]Y\Ë›[Š
KÜšYÚ[˜[Ù[]WØÛÝ[
NÂˆ\ÜÙ\Ù\HJ\˜Ø\ÙK›[šÜË›[Š
KÜšYÚ[˜[Û[š×ØÛÝ[
NÂˆÝŽ™œÎŽœ™[[Ý™WÙ\—Ø[
	ÛÜš×Ù\ŠK™^XÝ
œ™[[Ý™HØ[˜Ù[][Ûˆ\™XÝÜžHŠNÂˆB‚ˆÖÝ\ÝBˆ›ˆ\ÚÝÜÙ[[Z]YÚ[œÜXÝ[Û—ØØ[˜Ù[ØÛX\œ×ÜÝ[WÜ™]šY]×ÛÛ—Û\™ÙWØÜÝŠ
HÂˆ\ÙHÝŽš[ÎŽ•Üš]H\ÈÎÂˆ]ÛÜš×Ù\ˆHÝŽ™[ŽŽ[\Ù\Š
Kš›Ú[Š›Ü›X]Jˆ˜\˜Ú[›ÝX›ÛÚËY[[Z]YZ[œÜXÝ[Û‹XØ[˜Ù[^ßH‹ˆ]ZYŽ›™]×Ý

Bˆ
JNÂˆ]ØÛX[\H[\Ü˜\žPØ\ÙQ\™XÝÜžJÛÜš×Ù\‹˜ÛÛ™J
JNÂˆÝŽ™œÎŽ˜Ü™X]WÙ\Š	ÛÜš×Ù\ŠK™^XÝ
˜Ü™X]H[œÜXÝ[ÛˆØ[˜Ù[][Ûˆ\™XÝÜžHŠNÂˆ]ÜÝ—Ü]HÛÜš×Ù\‹š›Ú[Š›\™ÙKZ[œÜXÝ[Û‹˜ÜÝˆŠNÂˆ]š[HHÝŽ™œÎŽ‘š[NŽ˜Ü™X]J	˜ÜÝ—Ü]
K™^XÝ
˜Ü™X]H[œÜXÝ[ÛˆÔÕˆš^\™HŠNÂˆ]]]Üš]\ˆHÝŽš[ÎŽY•Üš]\ŽŽ›™]Êš[JNÂˆÜš]\‚ˆÜš]WØ[
ˆœÛÝ\˜ÙK\™Ù]™[][ÛœÚ\ÛÛ›™XÝ[Û—ÚYˆŠBˆ™^XÝ
Üš]H[œÜXÝ[ÛˆÔÕˆXY\ˆŠNÂˆ›Üˆ[™^[ˆ‹LÌ\Ú^™HÂˆÜš][ˆJÜš]\‹’[œÜXÝ[K[œÜXÝ™]KSPRS™XÛÜ™^Ú[™^HŠBˆ™^XÝ
Üš]H[œÜXÝ[ÛˆÔÕˆ›ÝÈŠNÂˆBˆÜš]\‹™›\Ú

K™^XÝ
™›\Ú[œÜXÝ[ÛˆÔÕˆš^\™HŠNÂˆ]]]\H\Ž˜]]ÛX][Û—ØÛÛ^
ˆÝ\\ŽŽ™[[×ØØ\ÙJ
Kˆ‹Ý\Ù[[Z]YZ[œÜXÝ[Û‹XØ[˜Ù[˜Ø\ÙKšœÛÛˆ‹ˆ
NÂˆ\œYÙHHÝ\\ŽŽ•ÛÜšÜÜXÙTYÙNŽ‘]NÂˆ\œÚÝ×Ú[\ÜÝÚ^˜\™HYNÂˆ\š[\ÜÚXY\œÈH™XÈVÈœÝ[WÜÛÝ\˜ÙH‹š[Ê
KœÝ[WÝ\™Ù]‹š[Ê
WNÂˆ\š[\ÜÜ™]šY]ÈH™XÈVÝ™XÈVÈ”Ý[H[H‹š[Ê
K”Ý[H™]H‹š[Ê
WWNÂˆ\š[\ÜÜ™XÛÜ™ØÛÝ[HLŒ×ÍMŽÂˆ\š[\ÜÜ]HÜÝ—Ü]×ÜÝš[™×ÛÜÜÞJ
Kš[×ÛÝÛ™Y

NÂˆ]ÜšYÚ[˜[ØÚ\ÚYH\˜Ø\ÙK˜XÝ]™WØÚ\ÚYÂˆ]ÜšYÚ[˜[Ù[]WØÛÝ[H\˜Ø\ÙK™[]Y\Ë›[Š
NÂˆ]ÜšYÚ[˜[Û[š×ØÛÝ[H\˜Ø\ÙK›[šÜË›[Š
NÂ‚ˆ\š[œÜXÝÙ[[Z]YÚ[\Ü

NÂˆ\ÜÙ\J\š[\ÜÚ[œÜXÝ[Û—ÝÛÜšÙ\‹š\×ÜÛÛYJ
JNÂˆ\ÜÙ\JX\œÚÝ×Ú[\ÜÝÚ^˜\™
NÂˆ\ÜÙ\J\š[\ÜÚXY\œËš\×Ù[\J
JNÂˆ\ÜÙ\J\š[\ÜÜ™]šY]Ëš\×Ù[\J
JNÂˆ\ÜÙ\Ù\HJ\š[\ÜÜ™XÛÜ™ØÛÝ[
NÂˆ]›ÙÜ™\ÜÈH\ˆš[\ÜÚ[œÜXÝ[Û—Ü›ÙÜ™\ÜÂˆ˜\×Ü™YŠ
Bˆ™^XÝ
š[œÜXÝ[ÛˆÛÜšÙ\ˆ^ÜÙ\È›ÙÜ™\ÜÈŠBˆ˜ÛÛ™J
NÂˆ]Ø[˜Ù[H\ˆš[\ÜÚ[œÜXÝ[Û—ØØ[˜Ù[ˆ˜\×Ü™YŠ
Bˆ™^XÝ
š[œÜXÝ[ÛˆÛÜšÙ\ˆ^ÜÙ\ÈØ[˜Ù[][ÛˆŠBˆ˜ÛÛ™J
NÂˆ]ÛÛ^HYÝZNŽÛÛ^Ž™Y˜][

NÂˆ]]]œ˜[YHHYœ˜[YNŽ‘œ˜[YNŽ—Û™]×ÚÚ]\Ý

NÂˆ]XY[™HHÝŽ[YNŽ’[œÝ[Ž››ÝÊ
H
ÈÝŽ[YNŽ‘\˜][ÛŽŽ™œ›ÛWÜÙXÜÊL
NÂˆ]]][YHHŒÂˆ]]]Ú\\ÈBˆ™[™\—ÚXY\Ü×Ø\Ùœ˜[YJ	˜ÛÛ^	›]]\	›]]œ˜[YK[YK™XÎŽ›™]Ê
JNÂˆÚ[H›ÙÜ™\ÜË›ØY
Ý\\ŽŽ“Ü™\š[™ÎŽ”™[^Y
HLÌˆ	‰ˆ\š[\ÜÚ[œÜXÝ[Û—ÝÛÜšÙ\‹š\×ÜÛÛYJ
BˆÂˆ\ÜÙ\JˆÝŽ[YNŽ’[œÝ[Ž››ÝÊ
HXY[™Kˆ›\™ÙHÔÕˆ[œÜXÝ[Ûˆ™\ÜÈ›ÙÜ™\ÜÈ™Y›Ü™HØ[˜Ù[][Ûˆ‚ˆ
NÂˆÝŽ™XYŽœÛY\
ÝŽ[YNŽ‘\˜][ÛŽŽ™œ›ÛWÛZ[\ÊŠJNÂˆ[YH
ÏHKŒÈŒŒÂˆÚ\\ÈH™[™\—ÚXY\Ü×Ø\Ùœ˜[YJ	˜ÛÛ^	›]]\	›]]œ˜[YK[YK™XÎŽ›™]Ê
JNÂˆBˆ]›ÝÜ×Ø]ØØ[˜Ù[H›ÙÜ™\ÜË›ØY
Ý\\ŽŽ“Ü™\š[™ÎŽ”™[^Y
NÂˆ\ÜÙ\J›ÝÜ×Ø]ØØ[˜Ù[HLÌœ›ÙÜ™\ÜÈØ\ÈÜ›ÝÜ×Ø]ØØ[˜Ù[HŠNÂˆ\ÜÙ\Jˆ›ÝÜ×Ø]ØØ[˜Ù[LÌˆš[œÜXÝ[ÛˆÛÛ\]Y™Y›Ü™HØ[˜Ù[][Ûˆ‚ˆ
NÂˆ\ÜÙ\Jš[™ÚXY\Ü×Ý^ÜÚ[
	œÚ\\ËØ[˜Ù[[œÜXÝ[ÛˆŠKš\×ÜÛÛYJ
JNÂˆ]ØØ[˜Ù[ØÛXÚÙYHÛXÚ×ÚXY\Ü×Ýš\ÚX›WÝ^
ˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆ	›]][YKˆ	œÚ\\ËˆØ[˜Ù[[œÜXÝ[Ûˆ‹ˆ
NÂˆ\ÜÙ\JØ[˜Ù[›ØY
Ý\\ŽŽ“Ü™\š[™ÎŽ”™[^Y
JNÂˆÚ[H\š[\ÜÚ[œÜXÝ[Û—ÝÛÜšÙ\‹š\×ÜÛÛYJ
HÂˆ\ÜÙ\JˆÝŽ[YNŽ’[œÝ[Ž››ÝÊ
HXY[™Kˆ˜Ø[˜Ù[YÔÕˆ[œÜXÝ[Ûˆ^]È‚ˆ
NÂˆÝŽ™XYŽœÛY\
ÝŽ[YNŽ‘\˜][ÛŽŽ™œ›ÛWÛZ[\ÊŠJNÂˆ[YH
ÏHKŒÈŒŒÂˆ™[™\—ÚXY\Ü×Ø\Ùœ˜[YJ	˜ÛÛ^	›]]\	›]]œ˜[YK[YK™XÎŽ›™]Ê
JNÂˆBˆ\ÜÙ\Ù\HJ\œÝ]\Ë’STÔ•S”ÔPÕSÓˆÐSÑSQŠNÂˆ\ÜÙ\JX\œÚÝ×Ú[\ÜÝÚ^˜\™
NÂˆ\ÜÙ\J\š[\ÜÚXY\œËš\×Ù[\J
JNÂˆ\ÜÙ\J\š[\ÜÜ™]šY]Ëš\×Ù[\J
JNÂˆ\ÜÙ\Ù\HJ\š[\ÜÜ™XÛÜ™ØÛÝ[
NÂˆ\ÜÙ\Ù\HJ\˜Ø\ÙK˜XÝ]™WØÚ\ÚYÜšYÚ[˜[ØÚ\ÚY
NÂˆ\ÜÙ\Ù\HJ\˜Ø\ÙK™[]Y\Ë›[Š
KÜšYÚ[˜[Ù[]WØÛÝ[
NÂˆ\ÜÙ\Ù\HJ\˜Ø\ÙK›[šÜË›[Š
KÜšYÚ[˜[Û[š×ØÛÝ[
NÂˆB‚ˆÖÝ\ÝBˆÖÚYÛ›Ü™HH›ÜZ[ˆ\ÚÝÜ[\ÜØØ[H[™RKX\XØ][Ûˆ[Z[™ÈXØÙ\[˜ÙH—Bˆ›ˆ\ÚÝÜÙ[[Z]YÚ[\ÜØ\Y\×ÍL×Ù[]Y\×Ø[™ÍL×Û[šÜ×Ùœ›ÛWÝÛÜšÙ\Š
HÂˆ\ÙHÝŽš[ÎŽ•Üš]H\ÈÎÂˆ]ÛÜš×Ù\ˆBˆÝŽ™[ŽŽ[\Ù\Š
Kš›Ú[Š›Ü›X]J˜\˜Ú[›ÝX›ÛÚËY[[Z]YMLË^ßH‹]ZYŽ›™]×Ý

JJNÂˆÝŽ™œÎŽ˜Ü™X]WÙ\Š	ÛÜš×Ù\ŠK™^XÝ
˜Ü™X]HØØ[Hš^\™H\™XÝÜžHŠNÂˆ]ÜÝ—Ü]HÛÜš×Ù\‹š›Ú[ŠLËY[]Y\ËMLË[[šÜË˜ÜÝˆŠNÂˆ]š[HHÝŽ™œÎŽ‘š[NŽ˜Ü™X]J	˜ÜÝ—Ü]
K™^XÝ
˜Ü™X]HØØ[HÔÕˆš^\™HŠNÂˆ]]]Üš]\ˆHÝŽš[ÎŽY•Üš]\ŽŽ›™]Êš[JNÂˆÜš]\‚ˆÜš]WØ[
ˆœ™XÛÜ™Ý\KÛÝ\˜ÙK\™Ù]™[][ÛœÚ\ÛÛ›™XÝ[Û—ÚYˆŠBˆ™^XÝ
Üš]HÔÕˆXY\ˆŠNÂˆ›Üˆ[™^[ˆ‹LÌ\Ú^™HÂˆÜš][ˆJÜš]\‹™[]K[]HÚ[™^Œ_KT”ÓÓ‹[]K^Ú[™^HŠBˆ™^XÝ
Üš]H[]H›ÝÈŠNÂˆBˆ›Üˆ[™^[ˆ‹LÌ\Ú^™HÂˆ]ÛÝ\˜ÙHH[™^	HLÌÂˆ]\™Ù]H
[™^
ˆÍÈ
ÈLÊH	HLÌÂˆÜš][ˆJˆÜš]\‹ˆ˜ÛÛ›™XÝ[Û‹[]HÜÛÝ\˜ÙNŒ_K[]HÝ\™Ù]Œ_KSPRS[šË^Ú[™^H‚ˆ
Bˆ™^XÝ
Üš]H™[][ÛœÚ\›ÝÈŠNÂˆBˆÜš]\‹™›\Ú

K™^XÝ
™›\ÚØØ[HÔÕˆš^\™HŠNÂˆ][œ]Øž]\ÈHÝŽ™œÎŽ›Y]Y]J	˜ÜÝ—Ü]
Bˆ™^XÝ
œÝ]ÔÕˆš^\™HŠBˆ›[Š
NÂ‚ˆ]]]\Bˆ\Ž˜]]ÛX][Û—ØÛÛ^
Ý\\ŽŽ™[[×ØØ\ÙJ
K‹Ý\Ù[[Z]YZ[\Ü\ØØ[K˜Ø\ÙKšœÛÛˆŠNÂˆ\˜˜XÚÙÜ›Ý[™Ú[\Ü×Ù[˜X›YHYNÂˆ\œYÙHHÝ\\ŽŽ•ÛÜšÜÜXÙTYÙNŽ‘]NÂˆ\š[\ÜÜ]HÜÝ—Ü]×ÜÝš[™×ÛÜÜÞJ
Kš[×ÛÝÛ™Y

NÂˆ\š[\ÜÚ[×Û™]×ØÚ\HYNÂˆ]ÛÛ^HYÝZNŽÛÛ^Ž™Y˜][

NÂˆ]]]œ˜[YHHYœ˜[YNŽ‘œ˜[YNŽ—Û™]×ÚÚ]\Ý

NÂˆ]]][YHHŒÂˆ]Ý\YHÝŽ[YNŽ’[œÝ[Ž››ÝÊ
NÂˆ]]]X^Ü›ÙÜ™\ÜÈHÂˆ]]]X^ÜÛÙœ˜[YWÛ\ÈHŒÂˆ]ÛÛ˜\ˆH™[™\—ÚXY\Ü×Ø\Ùœ˜[YJ	˜ÛÛ^	›]]\	›]]œ˜[YK[YK™XÎŽ›™]Ê
JNÂˆ]ÛY[WÛÜ[™YHÛXÚ×ÚXY\Ü×Ýš\ÚX›WÝ^
ˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆ	›]][YKˆ	ÛÛ˜\‹ˆ’[\Ü8 )ˆ‹ˆ
NÂˆ]Y[HH™[™\—ÚXY\Ü×Ø\Ùœ˜[YJ	˜ÛÛ^	›]]\	›]]œ˜[YK[YK™XÎŽ›™]Ê
JNÂˆ\ÜÙ\Jš[™ÚXY\Ü×Ý^ÜÚ[
	›Y[K’[\ÜÔÕ‹ÕÕˆŠKš\×ÜÛÛYJ
JNÂˆ]Ú[œÜXÝ[Û—ÜÝ\YHÛXÚ×ÚXY\Ü×Ýš\ÚX›WÝ^
ˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆ	›]][YKˆ	›Y[Kˆ’[\ÜÔÕ‹ÕÕˆ‹ˆ
NÂˆ\ÜÙ\J\š[\ÜÚ[œÜXÝ[Û—ÝÛÜšÙ\‹š\×ÜÛÛYJ
JNÂˆ\ÜÙ\JX\œÚÝ×Ú[\ÜÝÚ^˜\™
NÂˆ][œÜXÝ[Û—ÙXY[™HHÝ\Y
ÈÝŽ[YNŽ‘\˜][ÛŽŽ™œ›ÛWÜÙXÜÊL
NÂˆÚ[H\š[\ÜÚ[œÜXÝ[Û—ÝÛÜšÙ\‹š\×ÜÛÛYJ
HÂˆ\ÜÙ\JˆÝŽ[YNŽ’[œÝ[Ž››ÝÊ
H[œÜXÝ[Û—ÙXY[™Kˆ›\™ÙHÔÕˆ[œÜXÝ[ÛˆÛÛ\]\ÈÚ][ˆLÙXÛÛ™È‚ˆ
NÂˆÝŽ™XYŽœÛY\
ÝŽ[YNŽ‘\˜][ÛŽŽ™œ›ÛWÛZ[\Ê
JNÂˆ[YH
ÏHKŒÈŒŒÂˆ]œ˜[YWÜÝ\YHÝŽ[YNŽ’[œÝ[Ž››ÝÊ
NÂˆ™[™\—ÚXY\Ü×Ø\Ùœ˜[YJ	˜ÛÛ^	›]]\	›]]œ˜[YK[YK™XÎŽ›™]Ê
JNÂˆX^ÜÛÙœ˜[YWÛ\ÈBˆX^ÜÛÙœ˜[YWÛ\Ë›X^
œ˜[YWÜÝ\Y™[\ÙY

K˜\×ÜÙXÜ×Ù

H
ˆWÌŒ
NÂˆBˆ\ÜÙ\J\œÚÝ×Ú[\ÜÝÚ^˜\™
NÂˆ\ÜÙ\Ù\HJ\š[\ÜÜ™XÛÜ™ØÛÝ[MLÌ
NÂˆ\ÜÙ\Ù\HJ\š[\ÜÚXY\œË›[Š
KJNÂˆ\š[\ÜØÛÛ[[—ÛX\[™Ëœ™XÛÜ™Ý\HHœ™XÛÜ™Ý\H‹š[Ê
NÂˆ\š[\ÜØÛÛ[[—ÛX\[™ËœÛÝ\˜ÙHHœÛÝ\˜ÙH‹š[Ê
NÂˆ\š[\ÜØÛÛ[[—ÛX\[™Ë\™Ù]H\™Ù]‹š[Ê
NÂˆ\š[\ÜØÛÛ[[—ÛX\[™Ëœ™[][ÛœÚ\Hœ™[][ÛœÚ\‹š[Ê
NÂˆ\š[\ÜØÛÛ[[—ÛX\[™Ë˜ÛÛ›™XÝ[Û—ÚYH˜ÛÛ›™XÝ[Û—ÚY‹š[Ê
NÂˆ]ÛÛ\XÝÝšY]ÜÜHYÝZNŽ™XÌŠLŒLŒ
NÂˆ]Ú^˜\™Ú[š]X[H™[™\—ÚXY\Ü×Ø\Ùœ˜[YWØ]
ˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆ[YKˆ™XÎŽ›™]Ê
KˆÛÛ\XÝÝšY]ÜÜˆ
NÂˆ]ØÜ›ÛÜÚ[\ˆHš[™ÚXY\Ü×Ý^ÜÚ[
	Ú^˜\™Ú[š]X[”ÛÝ\˜ÙH[]HŠBˆ™^XÝ
š\ÚX›HX\[™ÈšY[Y[YšY\ÈH[\ÜX[ÙÈØÜ›Û\™XHŠNÂˆ]Ú^˜\™HØÜ›ÛÚXY\Ü×Ý[[Ý^Ø]ÝšY]ÜÜ
ˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆ	›]][YKˆ’[\Ü[È™]ÈÚ\‹ˆØÜ›ÛÜÚ[\‹ˆÛÛ\XÝÝšY]ÜÜˆ
NÂˆ\ÜÙ\Jˆš[™ÚXY\Ü×Ý^ÜÚ[
	Ú^˜\™’[\Ü[È™]ÈÚ\ŠKš\×ÜÛÛYJ
KˆÚ^˜\™^^ÎßNÈÝ]\Ï^ßNÈXY\œÏ^ÎßNÈX\[™Ï^ÎßH‹ˆÛÛXÝÚXY\Ü×Ý^Ê	Ú^˜\™
Kˆ\œÝ]\Ëˆ\š[\ÜÚXY\œËˆ\š[\ÜØÛÛ[[—ÛX\[™Ëœ™XÛÜ™Ý\Bˆ
NÂˆ]Ú[\ÜØÛXÚÙYHÛXÚ×ÚXY\Ü×Ýš\ÚX›WÝ^Ø]
ˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆ	›]][YKˆ	Ú^˜\™ˆ’[\Ü[È™]ÈÚ\‹ˆÛÛ\XÝÝšY]ÜÜˆ
NÂˆ\ÜÙ\J\™[[Z]YÚ[\ÜÝÛÜšÙ\‹š\×ÜÛÛYJ
JNÂˆ\ÜÙ\J\œÝ]\Ë˜ÛÛZ[œÊ’STÔ••S“’S‘ÈŠJNÂˆ\ÜÙ\JX\œÚÝ×Ú[\ÜÝÚ^˜\™
NÂˆ]XY[™HHÝ\Y
ÈÝŽ[YNŽ‘\˜][ÛŽŽ™œ›ÛWÜÙXÜÊN
NÂˆÚ[H\™[[Z]YÚ[\ÜÝÛÜšÙ\‹š\×ÜÛÛYJ
HÂˆ\ÜÙ\JˆÝŽ[YNŽ’[œÝ[Ž››ÝÊ
HXY[™Kˆ›\™ÙH\ÚÝÜ[\ÜÛÛ\]\ÈÚ][ˆNÙXÛÛ™È‚ˆ
NÂˆÝŽ™XYŽœÛY\
ÝŽ[YNŽ‘\˜][ÛŽŽ™œ›ÛWÛZ[\Ê
JNÂˆ[YH
ÏHKŒÈŒŒÂˆYˆ]ÛÛYJ›ÙÜ™\ÜÊHH	˜\™[[Z]YÚ[\ÜÜ›ÙÜ™\ÜÈÂˆX^Ü›ÙÜ™\ÜÈHX^Ü›ÙÜ™\ÜË›X^
›ÙÜ™\ÜË›ØY
Ý\\ŽŽ“Ü™\š[™ÎŽ”™[^Y
JNÂˆBˆ]œ˜[YWÜÝ\YHÝŽ[YNŽ’[œÝ[Ž››ÝÊ
NÂˆ™[™\—ÚXY\Ü×Ø\Ùœ˜[YJ	˜ÛÛ^	›]]\	›]]œ˜[YK[YK™XÎŽ›™]Ê
JNÂˆX^ÜÛÙœ˜[YWÛ\ÈBˆX^ÜÛÙœ˜[YWÛ\Ë›X^
œ˜[YWÜÝ\Y™[\ÙY

K˜\×ÜÙXÜ×Ù

H
ˆWÌŒ
NÂˆBˆ][\ÙYHÝ\Y™[\ÙY

NÂˆ\ÜÙ\Ù\HJ\˜Ø\ÙK™[]Y\Ë›[Š
KLÌ
NÂˆ\ÜÙ\Ù\HJ\˜Ø\ÙK›[šÜË›[Š
KLÌ
NÂˆ\ÜÙ\J\™[[Z]YÚ[\ÜØÛÝ[Ëš\×ÜÛÛYJ
JNÂˆ\ÜÙ\JˆX^Ü›ÙÜ™\ÜÈHLÌˆÛÜšÙ\ˆ›ÙÜ™\ÜÈ™XXÚYÛX^Ü›ÙÜ™\ÜßH‚ˆ
NÂˆ\š[ˆJˆÔÕ—ÑTÒÕÔÍL×ÍLÈ[œ]Øž]\Ï^Ú[œ]Øž]\ßH[]Y\Ï^ßH[šÜÏ^ßHÛÜšÙ\—Ü\×Ø\WÛ\Ï^ßHX^Ü›ÙÜ™\Ü×Ü›ÝÜÏ^ÛX^Ü›ÙÜ™\ÜßHX^ÜÛÙœ˜[YWÛ\Ï^ÛX^ÜÛÙœ˜[YWÛ\Î‹ŒßH‹ˆ\˜Ø\ÙK™[]Y\Ë›[Š
Kˆ\˜Ø\ÙK›[šÜË›[Š
Kˆ[\ÙY˜\×ÛZ[\Ê
Bˆ
NÂˆÝŽ™œÎŽœ™[[Ý™WÙ\—Ø[
	ÛÜš×Ù\ŠK™^XÝ
œ™[[Ý™HØØ[Hš^\™H\™XÝÜžHŠNÂˆB‚ˆÖÝ\ÝBˆÖÚYÛ›Ü™HH›ÜZ[ˆLËZ][HÜ˜\SÛÜšÙ\ˆØØ[HXØÙ\[˜ÙH—Bˆ›ˆÜ˜\[Ú[\ÜÝÛÜšÙ\—Ü›ØÙ\ÜÙ\×ÌL×Ú][\×ÝÚ]Ý]ÝZWÝ™XYÝÛÜšÊ
HÂˆ\ÙHÝŽš[ÎŽ•Üš]H\ÈÎÂˆ]ÛÜš×Ù\ˆBˆÝŽ™[ŽŽ[\Ù\Š
Kš›Ú[Š›Ü›X]J˜\˜Ú[›ÝX›ÛÚËYÜ˜\[\ØØ[K^ßH‹]ZYŽ›™]×Ý

JJNÂˆÝŽ™œÎŽ˜Ü™X]WÙ\Š	ÛÜš×Ù\ŠK™^XÝ
˜Ü™X]HØØ[Hš^\™H\™XÝÜžHŠNÂˆ]Ü˜\[Ü]HÛÜš×Ù\‹š›Ú[ŠŒLËZ][\Ë™Ü˜\[ŠNÂˆ]š[HHÝŽ™œÎŽ‘š[NŽ˜Ü™X]J	™Ü˜\[Ü]
K™^XÝ
˜Ü™X]HÜ˜\Sš^\™HŠNÂˆ]]]Üš]\ˆHÝŽš[ÎŽY•Üš]\ŽŽ›™]Êš[JNÂˆÜš]\‚ˆÜš]WØ[
ˆÜ˜\[[œÏWš‹ËÙÜ˜\[™Ü˜\˜]Ú[™Ë›Ü™ËÞ[œ×Ù^HYW›˜[YWˆ›ÜW››ÙWˆ]‹›˜[YOW›˜[YWˆ]‹\OWœÝš[™×‹ÏÜ˜\YÙYY˜][W™\™XÝYˆŠBˆ™^XÝ
Üš]HÜ˜\SXY\ˆŠNÂˆ›Üˆ[™^[ˆ‹ŒLÌ\Ú^™HÂˆÜš][ˆJˆÜš]\‹ˆ›ÙHYW›žÚ[™^W]HÙ^OW›˜[YW‘[]HÚ[™^OÙ]OÛ›ÙOˆ‚ˆ
Bˆ™^XÝ
Üš]HÜ˜\S[]HŠNÂˆBˆ›Üˆ[™^[ˆ‹ŽLÌ\Ú^™HÂˆ]ÛÝ\˜ÙHH[™^	HLÌÂˆ]\™Ù]H
[™^
ˆÍÈ
ÈLÊH	HLÌÂˆÜš][ˆJˆÜš]\‹ˆYÙHYW™^Ú[™^WˆÛÝ\˜ÙOW›žÜÛÝ\˜Ù_Wˆ\™Ù]W›žÝ\™Ù]W‹Ïˆ‚ˆ
Bˆ™^XÝ
Üš]HÜ˜\S™[][ÛœÚ\ŠNÂˆBˆÜš]\‚ˆÜš]WØ[
ˆÙÜ˜\ÙÜ˜\[ˆŠBˆ™^XÝ
Üš]HÜ˜\S›ÛÝ\ˆŠNÂˆÜš]\‹™›\Ú

K™^XÝ
™›\ÚÜ˜\Sš^\™HŠNÂˆ][œ]Øž]\ÈHÝŽ™œÎŽ›Y]Y]J	™Ü˜\[Ü]
Bˆ™^XÝ
œÝ]Ü˜\Sš^\™HŠBˆ›[Š
NÂˆ]Ý\YHÝŽ[YNŽ’[œÝ[Ž››ÝÊ
NÂˆ]™XÙZ]™\ˆHÝ\\ŽŽœÜ]Û—Ú[\˜Ú[™ÙWÚ[\ÜÝÛÜšÙ\ŠˆÜ˜\[Ü]×ÜÝš[™×ÛÜÜÞJ
Kš[×ÛÝÛ™Y

Kˆ]ZYŽ›™]×Ý

Kˆ‘ÔTS‹ˆ
Bˆ™^XÝ
œØØ[HÛÜšÙ\ˆÝ\ÈŠNÂˆ]
Ë›Ü›X]™\Ý[
HH™XÙZ]™\‚ˆœ™XÝ—Ý[Y[Ý]
ÝŽ[YNŽ‘\˜][ÛŽŽ™œ›ÛWÜÙXÜÊŒ
JBˆ™^XÝ
ŒLËZ][HÛÜšÙ\ˆÛÛ\]\ÈÚ][ˆŒÙXÛÛ™ÈŠNÂˆ]^[ØYH™\Ý[™^XÝ
ŒLËZ][HÜ˜\S^[ØY˜[Y]\ÈŠNÂˆ][\ÙYHÝ\Y™[\ÙY

NÂˆ\ÜÙ\Ù\HJ›Ü›X]‘ÔTSŠNÂˆ\ÜÙ\J^[ØYš\×ØÚ\Ú][\ÊNÂˆ]]]ÜÝ—Ü™XY\ˆHÜÝŽŽ”™XY\ŽŽ™œ›ÛWÜ™XY\Š^[ØY˜ÜÝ—Øž]\Ë˜\×ÜÛXÙJ
JNÂˆ][\ÜYÜ›ÝÜÈHÜÝ—Ü™XY\‹œ™XÛÜ™Ê
K˜ÛÝ[

NÂˆ\ÜÙ\Ù\HJ[\ÜYÜ›ÝÜËLÌ
NÂˆ\š[ˆJˆ‘ÔTSÌL×ÔÐÐSH[œ]Øž]\Ï^Ú[œ]Øž]\ßHÜÝ—Øž]\Ï^ßH][\Ï^Ú[\ÜYÜ›ÝÜßHÛÜšÙ\—Ù[\ÙYÛ\Ï^ßH‹ˆ^[ØY˜ÜÝ—Øž]\Ë›[Š
Kˆ[\ÙY˜\×ÛZ[\Ê
Bˆ
NÂˆÝŽ™œÎŽœ™[[Ý™WÙ\—Ø[
	ÛÜš×Ù\ŠK™^XÝ
œ™[[Ý™HØØ[Hš^\™H\™XÝÜžHŠNÂˆB‚ˆÖÝ\ÝBˆÖÚYÛ›Ü™HH›ÜZ[ˆ[™]ËY[™Ü˜\S[\ÜRHXØÙ\[˜ÙH]LÈ][\È—Bˆ›ˆÜ˜\[Ú[\ÜØ\Y\×ÌL×Ú][\×ÝÚ]Ý]Ø›ØÚÚ[™×ÝWÝZJ
HÂˆ\ÙHÝŽš[ÎŽ•Üš]H\ÈÎÂˆ\ÙHÝŽ[YNŽ’[œÝ[Â‚ˆ]ÛÜš×Ù\ˆBˆÝŽ™[ŽŽ[\Ù\Š
Kš›Ú[Š›Ü›X]J˜\˜Ú[›ÝX›ÛÚËYÜ˜\[]ZK\ØØ[K^ßH‹]ZYŽ›™]×Ý

JJNÂˆÝŽ™œÎŽ˜Ü™X]WÙ\Š	ÛÜš×Ù\ŠK™^XÝ
˜Ü™X]HÜ˜\SRHØØ[H\™XÝÜžHŠNÂˆ]Ü˜\[Ü]HÛÜš×Ù\‹š›Ú[ŠŒLËZ][\Ë™Ü˜\[ŠNÂˆ]š[HHÝŽ™œÎŽ‘š[NŽ˜Ü™X]J	™Ü˜\[Ü]
K™^XÝ
˜Ü™X]HÜ˜\Sš^\™HŠNÂˆ]]]Üš]\ˆHÝŽš[ÎŽY•Üš]\ŽŽ›™]Êš[JNÂˆÜš]\‚ˆÜš]WØ[
ˆÜ˜\[[œÏWš‹ËÙÜ˜\[™Ü˜\˜]Ú[™Ë›Ü™ËÞ[œ×Ù^HYW›˜[YWˆ›ÜW››ÙWˆ]‹›˜[YOW›˜[YWˆ]‹\OWœÝš[™×‹ÏÜ˜\YÙYY˜][W™\™XÝYˆŠBˆ™^XÝ
Üš]HÜ˜\SXY\ˆŠNÂˆ›Üˆ[™^[ˆ‹ŒLÌ\Ú^™HÂˆÜš][ˆJˆÜš]\‹ˆ›ÙHYW›žÚ[™^W]HÙ^OW›˜[YW‘[]HÚ[™^OÙ]OÛ›ÙOˆ‚ˆ
Bˆ™^XÝ
Üš]HÜ˜\S[]HŠNÂˆBˆ›Üˆ[™^[ˆ‹ŽLÌ\Ú^™HÂˆ]ÛÝ\˜ÙHH[™^	HLÌÂˆ]\™Ù]H
[™^
ˆÍÈ
ÈLÊH	HLÌÂˆÜš][ˆJˆÜš]\‹ˆYÙHYW™^Ú[™^WˆÛÝ\˜ÙOW›žÜÛÝ\˜Ù_Wˆ\™Ù]W›žÝ\™Ù]W‹Ïˆ‚ˆ
Bˆ™^XÝ
Üš]HÜ˜\S™[][ÛœÚ\ŠNÂˆBˆÜš]\‚ˆÜš]WØ[
ˆÙÜ˜\ÙÜ˜\[ˆŠBˆ™^XÝ
Üš]HÜ˜\S›ÛÝ\ˆŠNÂˆÜš]\‹™›\Ú

K™^XÝ
™›\ÚÜ˜\Sš^\™HŠNÂˆ][œ]Øž]\ÈHÝŽ™œÎŽ›Y]Y]J	™Ü˜\[Ü]
Bˆ™^XÝ
œÝ]Ü˜\Sš^\™HŠBˆ›[Š
NÂ‚ˆ]]]\Bˆ\Ž˜]]ÛX][Û—ØÛÛ^
Ý\\ŽŽ™[[×ØØ\ÙJ
K‹Ý\ÙÜ˜\[LLË]ZKZ[\Ü˜Ø\ÙKšœÛÛˆŠNÂˆ\˜˜XÚÙÜ›Ý[™Ú[\Ü×Ù[˜X›YHYNÂˆ\š[\ÜÚ[×Û™]×ØÚ\HYNÂˆ\š[\ÜÜ]HÜ˜\[Ü]×ÜÝš[™×ÛÜÜÞJ
Kš[×ÛÝÛ™Y

NÂˆ\œYÙHHÝ\\ŽŽ•ÛÜšÜÜXÙTYÙNŽ‘]NÂˆ]ÜšYÚ[˜[ØÚ\ÚYH\˜Ø\ÙK˜XÝ]™WØÚ\ÚYÂˆ\š[\ÜÙÜ˜\[

NÂˆ\ÜÙ\J\š[\˜Ú[™ÙWÚ[\ÜÝÛÜšÙ\‹š\×ÜÛÛYJ
JNÂ‚ˆ]ÛÛ^HYÝZNŽÛÛ^Ž™Y˜][

NÂˆ]]]œ˜[YHHYœ˜[YNŽ‘œ˜[YNŽ—Û™]×ÚÚ]\Ý

NÂˆ]]][YHHŒÂˆ]Ý\YH[œÝ[Ž››ÝÊ
NÂˆ]XY[™HHÝ\Y
ÈÝŽ[YNŽ‘\˜][ÛŽŽ™œ›ÛWÜÙXÜÊN
NÂˆ]]]ZWÙœ˜[Y\ÈH\Ú^™NÂˆ]]]X^ÝZWÙœ˜[YWÛœÈHLLŽÂˆ]]]X^ÝZWÙœ˜[YWÛ[X™\ˆH\Ú^™NÂˆ]]]X^ÝZWÙœ˜[YWÜ\Ù\ÈHÝ\\ŽŽ\\]T\ÙTØ[\NŽ™Y˜][

NÂˆÚ[H\š[\˜Ú[™ÙWÚ[\ÜÝÛÜšÙ\‹š\×ÜÛÛYJ
Bˆ\™[[Z]YÚ[\ÜÝÛÜšÙ\‹š\×ÜÛÛYJ
Bˆ\™[[Z]YÚ[\ÜÜÛ˜\ÚÝš\×ÜÛÛYJ
BˆÂˆ\ÜÙ\Jˆ[œÝ[Ž››ÝÊ
HXY[™KˆŒLËZ][HÜ˜\S[\ÜÛÛ\]\È›ÝYÚHRH‚ˆ
NÂˆÝŽ™XYŽœÛY\
ÝŽ[YNŽ‘\˜][ÛŽŽ™œ›ÛWÛZ[\ÊŠJNÂˆ[YH
ÏHKŒÈŒŒÂˆÝ\\ŽŽ˜ÛX\—Ø\Ý\]WÜ\ÙWÜØ[\J
NÂˆ]œ˜[YWÜÝ\YH[œÝ[Ž››ÝÊ
NÂˆ™[™\—ÚXY\Ü×Ø\Ùœ˜[YJ	˜ÛÛ^	›]]\	›]]œ˜[YK[YK™XÎŽ›™]Ê
JNÂˆZWÙœ˜[Y\È
ÏHNÂˆ]œ˜[YWÛœÈHœ˜[YWÜÝ\Y™[\ÙY

K˜\×Û˜[›ÜÊ
NÂˆ]\Ù\ÈHÝ\\ŽŽZÙWØ\Ý\]WÜ\ÙWÜØ[\J
K[Ü˜\ÛÜ—ÙY˜][

NÂˆYˆœ˜[YWÛœÈˆX^ÝZWÙœ˜[YWÛœÈÂˆX^ÝZWÙœ˜[YWÛœÈHœ˜[YWÛœÎÂˆX^ÝZWÙœ˜[YWÛ[X™\ˆHZWÙœ˜[Y\ÎÂˆX^ÝZWÙœ˜[YWÜ\Ù\ÈH\Ù\ÎÂˆBˆBˆ][\ÙYHÝ\Y™[\ÙY

NÂˆ]š[˜[Ù[]WØÛÝ[H\˜Ø\ÙK™[]Y\Ë›[Š
NÂˆ]š[˜[Û[š×ØÛÝ[H\˜Ø\ÙK›[šÜË›[Š
NÂˆ]š[˜[ØÚ\ÚYH\˜Ø\ÙK˜XÝ]™WØÚ\ÚYÂˆ]š[˜[ÜÝ]\ÈH\œÝ]\Ë˜ÛÛ™J
NÂˆÝŽ™œÎŽœ™[[Ý™WÙ\—Ø[
	ÛÜš×Ù\ŠK™^XÝ
œ™[[Ý™HÜ˜\SRHØØ[H\™XÝÜžHŠNÂ‚ˆ\ÜÙ\Û™HJš[˜[ØÚ\ÚYÜšYÚ[˜[ØÚ\ÚY
NÂˆ\ÜÙ\Ù\HJš[˜[Ù[]WØÛÝ[LÌ
NÂˆ\ÜÙ\Ù\HJš[˜[Û[š×ØÛÝ[LÌ
NÂˆ\ÜÙ\Jˆš[˜[ÜÝ]\ËœÝ\×ÝÚ]
‘ÔTSSTÔ•0­ÈŠKˆžÙš[˜[ÜÝ]\ßH‚ˆ
NÂˆ\š[ˆJˆ‘ÔTSÕRWÌL×ÔTÑTÈX^Ùœ˜[YO^ßHX^Ùœ˜[YWÛ[X™\^ßH\]WÛ\Ï^Î‹ŒßHÝ]WÜ™\\™WÛ\Ï^Î‹ŒßHÙ[˜[Ü[™[Û\Ï^Î‹ŒßHÚ\ØØ[˜\×Û\Ï^Î‹ŒßHÚ\Ø[˜[\Ú\×Û\Ï^Î‹ŒßH\Ù\Ï^ÎßH‹ˆX^ÝZWÙœ˜[YWÛœÈ\ÈÈWÌÌŒˆX^ÝZWÙœ˜[YWÛ[X™\‹ˆX^ÝZWÙœ˜[YWÜ\Ù\ËÝ[ÛœÈ\ÈÈWÌÌŒˆX^ÝZWÙœ˜[YWÜ\Ù\ËœÝ]WÜ™\\™WÛœÈ\ÈÈWÌÌŒˆX^ÝZWÙœ˜[YWÜ\Ù\Ë˜Ù[˜[Ü[™[ÛœÈ\ÈÈWÌÌŒˆX^ÝZWÙœ˜[YWÜ\Ù\Ë˜Ú\ØØ[˜\×Ü[™[ÛœÈ\ÈÈWÌÌŒˆX^ÝZWÙœ˜[YWÜ\Ù\Ë˜Ú\Ø[˜[\Ú\×Ü[™[ÛœÈ\ÈÈWÌÌŒˆX^ÝZWÙœ˜[YWÜ\Ù\Ëˆ
NÂˆ\ÜÙ\JˆX^ÝZWÙœ˜[YWÛœÈM—ÍÌÌˆ‘Ü˜\S[\ÜRHœ˜[YHÛÚÈßHœÈ‹ˆX^ÝZWÙœ˜[YWÛœÂˆ
NÂˆ\š[ˆJˆ‘ÔTSÕRWÌLÈ[œ]Øž]\Ï^Ú[œ]Øž]\ßH[]Y\Ï^Ùš[˜[Ù[]WØÛÝ[H[šÜÏ^Ùš[˜[Û[š×ØÛÝ[H[\ÙYÛ\Ï^ßHZWÙœ˜[Y\Ï^ÝZWÙœ˜[Y\ßHX^ÝZWÙœ˜[YWÛ\Ï^Î‹ŒßH‹ˆ[\ÙY˜\×ÛZ[\Ê
KˆX^ÝZWÙœ˜[YWÛœÈ\ÈÈWÌÌŒˆ
NÂˆB‚ˆÖÝ\ÝBˆ›ˆ\ÚÝÜÙÜ˜\[ØØ[˜Ù[ÚÙY\×ØXÝ]™WØÚ\Ý[˜Ú[™ÙYØ]ÌL×Ú][\Ê
HÂˆ\ÙHÝŽš[ÎŽ•Üš]H\ÈÎÂˆ\ÙHÝŽ[YNŽ’[œÝ[Â‚ˆ]ÛÜš×Ù\ˆHÝŽ™[ŽŽ[\Ù\Š
Kš›Ú[Š›Ü›X]Jˆ˜\˜Ú[›ÝX›ÛÚËYÜ˜\[XØ[˜Ù[]ZK^ßH‹ˆ]ZYŽ›™]×Ý

Bˆ
JNÂˆ]ØÛX[\H[\Ü˜\žPØ\ÙQ\™XÝÜžJÛÜš×Ù\‹˜ÛÛ™J
JNÂˆÝŽ™œÎŽ˜Ü™X]WÙ\Š	ÛÜš×Ù\ŠK™^XÝ
˜Ü™X]HÜ˜\SØ[˜Ù[][Ûˆ\™XÝÜžHŠNÂˆ]Ü˜\[Ü]HÛÜš×Ù\‹š›Ú[ŠŒLËZ][\Ë™Ü˜\[ŠNÂˆ]š[HHÝŽ™œÎŽ‘š[NŽ˜Ü™X]J	™Ü˜\[Ü]
K™^XÝ
˜Ü™X]HÜ˜\SØ[˜Ù[][Ûˆ[œ]ŠNÂˆ]]]Üš]\ˆHÝŽš[ÎŽY•Üš]\ŽŽ›™]Êš[JNÂˆÜš]\‚ˆÜš]WØ[
ˆÜ˜\[[œÏWš‹ËÙÜ˜\[™Ü˜\˜]Ú[™Ë›Ü™ËÞ[œ×Ù^HYW›˜[YWˆ›ÜW››ÙWˆ]‹›˜[YOW›˜[YWˆ]‹\OWœÝš[™×‹ÏÜ˜\YÙYY˜][W™\™XÝYˆŠBˆ™^XÝ
Üš]HÜ˜\SXY\ˆŠNÂˆ›Üˆ[™^[ˆ‹ŒLÌ\Ú^™HÂˆÜš][ˆJˆÜš]\‹ˆ›ÙHYW›žÚ[™^W]HÙ^OW›˜[YW‘[]HÚ[™^OÙ]OÛ›ÙOˆ‚ˆ
Bˆ™^XÝ
Üš]HÜ˜\S[]HŠNÂˆBˆ›Üˆ[™^[ˆ‹ŽLÌ\Ú^™HÂˆ]ÛÝ\˜ÙHH[™^	HLÌÂˆ]\™Ù]H
[™^
ˆÍÈ
ÈLÊH	HLÌÂˆÜš][ˆJˆÜš]\‹ˆYÙHYW™^Ú[™^WˆÛÝ\˜ÙOW›žÜÛÝ\˜Ù_Wˆ\™Ù]W›žÝ\™Ù]W‹Ïˆ‚ˆ
Bˆ™^XÝ
Üš]HÜ˜\S™[][ÛœÚ\ŠNÂˆBˆÜš]\‚ˆÜš]WØ[
ˆÙÜ˜\ÙÜ˜\[ˆŠBˆ™^XÝ
Üš]HÜ˜\S›ÛÝ\ˆŠNÂˆÜš]\‹™›\Ú

K™^XÝ
™›\ÚÜ˜\S[œ]ŠNÂˆ][œ]Øž]\ÈHÝŽ™œÎŽ›Y]Y]J	™Ü˜\[Ü]
Bˆ™^XÝ
œÝ]Ü˜\SØ[˜Ù[][Ûˆ[œ]ŠBˆ›[Š
NÂ‚ˆ]]]\Bˆ\Ž˜]]ÛX][Û—ØÛÛ^
Ý\\ŽŽ™[[×ØØ\ÙJ
K‹Ý\ÙÜ˜\[XØ[˜Ù[]ZK˜Ø\ÙKšœÛÛˆŠNÂˆ\˜˜XÚÙÜ›Ý[™Ú[\Ü×Ù[˜X›YHYNÂˆ\š[\ÜÚ[×Û™]×ØÚ\HYNÂˆ\š[\ÜÜ]HÜ˜\[Ü]×ÜÝš[™×ÛÜÜÞJ
Kš[×ÛÝÛ™Y

NÂˆ\œYÙHHÝ\\ŽŽ•ÛÜšÜÜXÙTYÙNŽ‘]NÂˆ]ÜšYÚ[˜[ØÚ\ÚYH\˜Ø\ÙK˜XÝ]™WØÚ\ÚYÂˆ]ÜšYÚ[˜[Ù[]WØÛÝ[H\˜Ø\ÙK™[]Y\Ë›[Š
NÂˆ]ÜšYÚ[˜[Û[š×ØÛÝ[H\˜Ø\ÙK›[šÜË›[Š
NÂˆ\š[\ÜÙÜ˜\[

NÂˆ\ÜÙ\J\š[\˜Ú[™ÙWÚ[\ÜÝÛÜšÙ\‹š\×ÜÛÛYJ
JNÂ‚ˆÝŽ™XYŽœÛY\
ÝŽ[YNŽ‘\˜][ÛŽŽ™œ›ÛWÛZ[\ÊL
JNÂˆ]ÛÛ^HYÝZNŽÛÛ^Ž™Y˜][

NÂˆ]]]œ˜[YHHYœ˜[YNŽ‘œ˜[YNŽ—Û™]×ÚÚ]\Ý

NÂˆ]]][YHHŒÂˆ]Ú\\ÈH™[™\—ÚXY\Ü×Ø\Ùœ˜[YJ	˜ÛÛ^	›]]\	›]]œ˜[YK[YK™XÎŽ›™]Ê
JNÂˆ\ÜÙ\Jš[™ÚXY\Ü×Ý^ÜÚ[
	œÚ\\ËØ[˜Ù[[\ÜŠKš\×ÜÛÛYJ
JNÂˆ]Ø[˜Ù[ÜÝ\YH[œÝ[Ž››ÝÊ
NÂˆ]ØØ[˜Ù[HÛXÚ×ÚXY\Ü×Ýš\ÚX›WÝ^
ˆ	˜ÛÛ^ˆ	›]]\ˆ	›]]œ˜[YKˆ	›]][YKˆ	œÚ\\ËˆØ[˜Ù[[\Ü‹ˆ
NÂˆ\ÜÙ\Jˆ\š[\˜Ú[™ÙWÚ[\ÜÝÛÜšÙ\‚ˆ˜\×Ü™YŠ
Bˆš\×ÜÛÛYWØ[™
Ý\\ŽŽ’[\˜Ú[™ÙR[\ÜÛÜšÙ\ŽŽ˜Ø[˜Ù[][Û—Ü™\]Y\ÝY
KˆHRH]ÛˆÚYÛ˜[ÈH[\˜Ú[™ÙHÛÜšÙ\ˆ‚ˆ
NÂ‚ˆ]XY[™HHØ[˜Ù[ÜÝ\Y
ÈÝŽ[YNŽ‘\˜][ÛŽŽ™œ›ÛWÜÙXÜÊL
NÂˆ]]]ZWÙœ˜[Y\ÈH\Ú^™NÂˆ]]]X^ÝZWÙœ˜[YWÛœÈHLLŽÂˆÚ[H\š[\˜Ú[™ÙWÚ[\ÜÝÛÜšÙ\‹š\×ÜÛÛYJ
HÂˆ\ÜÙ\J[œÝ[Ž››ÝÊ
HXY[™K˜Ø[˜Ù[YÜ˜\SÛÜšÙ\ˆ^]ÈŠNÂˆÝŽ™XYŽœÛY\
ÝŽ[YNŽ‘\˜][ÛŽŽ™œ›ÛWÛZ[\ÊŠJNÂˆ[YH
ÏHKŒÈŒŒÂˆ]œ˜[YWÜÝ\YH[œÝ[Ž››ÝÊ
NÂˆ™[™\—ÚXY\Ü×Ø\Ùœ˜[YJ	˜ÛÛ^	›]]\	›]]œ˜[YK[YK™XÎŽ›™]Ê
JNÂˆX^ÝZWÙœ˜[YWÛœÈHX^ÝZWÙœ˜[YWÛœË›X^
œ˜[YWÜÝ\Y™[\ÙY

K˜\×Û˜[›ÜÊ
JNÂˆZWÙœ˜[Y\È
ÏHNÂˆBˆ\ÜÙ\Jˆ\œÝ]\ËœÝ\×ÝÚ]
‘ÔTSSTÔ•ÐSÑSQ0­ÈŠKˆžßH‹ˆ\œÝ]\Âˆ
NÂˆ\ÜÙ\Ù\HJ\˜Ø\ÙK˜XÝ]™WØÚ\ÚYÜšYÚ[˜[ØÚ\ÚY
NÂˆ\ÜÙ\Ù\HJ\˜Ø\ÙK™[]Y\Ë›[Š
KÜšYÚ[˜[Ù[]WØÛÝ[
NÂˆ\ÜÙ\Ù\HJ\˜Ø\ÙK›[šÜË›[Š
KÜšYÚ[˜[Û[š×ØÛÝ[
NÂˆ]Ø[˜Ù[][Û—Û\ÈHØ[˜Ù[ÜÝ\Y™[\ÙY

K˜\×ÛZ[\Ê
NÂˆ\ÜÙ\JØ[˜Ù[][Û—Û\ÈWÌ˜Ø[˜Ù[ÛÚÈØØ[˜Ù[][Û—Û\ßH\ÈŠNÂˆ\š[ˆJˆ‘ÔTSÐÐSÑSÌLÈ[œ]Øž]\Ï^Ú[œ]Øž]\ßHØ[˜Ù[][Û—Û\Ï^ØØ[˜Ù[][Û—Û\ßHZWÙœ˜[Y\Ï^ÝZWÙœ˜[Y\ßHX^ÝZWÙœ˜[YWÛ\Ï^Î‹ŒßHØ\ÙWÜ™\Ù\™Y]YH‹ˆX^ÝZWÙœ˜[YWÛœÈ\ÈÈWÌÌŒˆ
NÂˆB‚ˆÖÝ\ÝBˆ›ˆÜ˜\[ÝZWÜ™Z™XÝ×Û\™ÙWÝ[˜Ø]YÚ[\ÜÝÚ]Ý]Û]]][™×ØXÝ]™WØÚ\

HÂˆ\ÙHÝŽš[ÎŽ•Üš]H\ÈÎÂˆ\ÙHÝŽ[YNŽ’[œÝ[Â‚ˆ]ÛÜš×Ù\ˆHÝŽ™[ŽŽ[\Ù\Š
Kš›Ú[Š›Ü›X]Jˆ˜\˜Ú[›ÝX›ÛÚËYÜ˜\[][˜Ø]Y]ZK^ßH‹ˆ]ZYŽ›™]×Ý

Bˆ
JNÂˆÝŽ™œÎŽ˜Ü™X]WÙ\Š	ÛÜš×Ù\ŠK™^XÝ
˜Ü™X]HÜ˜\S˜Z[\™H\™XÝÜžHŠNÂˆ]ØÛX[\H[\Ü˜\žPØ\ÙQ\™XÝÜžJÛÜš×Ù\‹˜ÛÛ™J
JNÂˆ]Ü˜\[Ü]HÛÜš×Ù\‹š›Ú[Š[˜Ø]YLLËZ][\Ë™Ü˜\[ŠNÂˆ]š[HHÝŽ™œÎŽ‘š[NŽ˜Ü™X]J	™Ü˜\[Ü]
K™^XÝ
˜Ü™X]HX[›Ü›YYÜ˜\Sš^\™HŠNÂˆ]]]Üš]\ˆHÝŽš[ÎŽY•Üš]\ŽŽ›™]Êš[JNÂˆÜš]\‚ˆÜš]WØ[
ˆÜ˜\[[œÏWš‹ËÙÜ˜\[™Ü˜\˜]Ú[™Ë›Ü™ËÞ[œ×Ù^HYW›˜[YWˆ›ÜW››ÙWˆ]‹›˜[YOW›˜[YWˆ]‹\OWœÝš[™×‹ÏÜ˜\YÙYY˜][W™\™XÝYˆŠBˆ™^XÝ
Üš]HÜ˜\SXY\ˆŠNÂˆ›Üˆ[™^[ˆ‹ŒLÌ\Ú^™HÂˆÜš][ˆJˆÜš]\‹ˆ›ÙHYW›žÚ[™^W]HÙ^OW›˜[YW‘[]HÚ[™^OÙ]OÛ›ÙOˆ‚ˆ
Bˆ™^XÝ
Üš]HÜ˜\S[]HŠNÂˆBˆ›Üˆ[™^[ˆ‹ŽLÌ\Ú^™HÂˆ]ÛÝ\˜ÙHH[™^	HLÌÂˆ]\™Ù]H
[™^
ˆÍÈ
ÈLÊH	HLÌÂˆÜš][ˆJˆÜš]\‹ˆYÙHYW™^Ú[™^WˆÛÝ\˜ÙOW›žÜÛÝ\˜Ù_Wˆ\™Ù]W›žÝ\™Ù]W‹Ïˆ‚ˆ
Bˆ™^XÝ
Üš]HÜ˜\S™[][ÛœÚ\ŠNÂˆBˆÜš]\‚ˆÜš]WØ[
ˆÙÜ˜\ÙÜ˜\[ŠBˆ™^XÝ
Üš]H[X™\˜][H[˜Ø]YÜ˜\S›ÛÝ\ˆŠNÂˆÜš]\‹™›\Ú

K™^XÝ
™›\ÚX[›Ü›YYÜ˜\Sš^\™HŠNÂˆ][œ]Øž]\ÈHÝŽ™œÎŽ›Y]Y]J	™Ü˜\[Ü]
Bˆ™^XÝ
œÝ]X[›Ü›YYÜ˜\Sš^\™HŠBˆ›[Š
NÂ‚ˆ]Ø\ÙHHÝ\\ŽŽ™[[×ØØ\ÙJ
NÂˆ]ÜšYÚ[˜[ØÚ\ÚYHØ\ÙK˜XÝ]™WØÚ\ÚYÂˆ]ÜšYÚ[˜[Ù[]WØÛÝ[HØ\ÙK™[]Y\Ë›[Š
NÂˆ]ÜšYÚ[˜[Û[š×ØÛÝ[HØ\ÙK›[šÜË›[Š
NÂˆ]]]\H\Ž˜]]ÛX][Û—ØÛÛ^
Ø\ÙK‹Ý\ÙÜ˜\[][˜Ø]Y]ZKZ[\Ü˜Ø\ÙKšœÛÛˆŠNÂˆ\˜˜XÚÙÜ›Ý[™Ú[\Ü×Ù[˜X›YHYNÂˆ\š[\ÜÚ[×Û™]×ØÚ\HYNÂˆ\š[\ÜÜ]HÜ˜\[Ü]×ÜÝš[™×ÛÜÜÞJ
Kš[×ÛÝÛ™Y

NÂˆ\œYÙHHÝ\\ŽŽ•ÛÜšÜÜXÙTYÙNŽ‘]NÂˆ\š[\ÜÙÜ˜\[

NÂˆ\ÜÙ\J\š[\˜Ú[™ÙWÚ[\ÜÝÛÜšÙ\‹š\×ÜÛÛYJ
JNÂ‚ˆ]ÛÛ^HYÝZNŽÛÛ^Ž™Y˜][

NÂˆ]]]œ˜[YHHYœ˜[YNŽ‘œ˜[YNŽ—Û™]×ÚÚ]\Ý

NÂˆ]]][YHHŒÂˆ]Ý\YH[œÝ[Ž››ÝÊ
NÂˆ]XY[™HHÝ\Y
ÈÝŽ[YNŽ‘\˜][ÛŽŽ™œ›ÛWÜÙXÜÊLŒ
NÂˆ]]]ZWÙœ˜[Y\ÈH\Ú^™NÂˆ]]]X^ÝZWÙœ˜[YWÛœÈHLLŽÂˆÚ[H\š[\˜Ú[™ÙWÚ[\ÜÝÛÜšÙ\‹š\×ÜÛÛYJ
HÂˆ\ÜÙ\Jˆ[œÝ[Ž››ÝÊ
HXY[™Kˆ[˜Ø]YLËZ][HÜ˜\S[\Ü™]\›œÈ[ˆ\œ›Üˆ›ÝYÚHRH‚ˆ
NÂˆÝŽ™XYŽœÛY\
ÝŽ[YNŽ‘\˜][ÛŽŽ™œ›ÛWÛZ[\ÊŠJNÂˆ[YH
ÏHKŒÈŒŒÂˆ]œ˜[YWÜÝ\YH[œÝ[Ž››ÝÊ
NÂˆ™[™\—ÚXY\Ü×Ø\Ùœ˜[YJ	˜ÛÛ^	›]]\	›]]œ˜[YK[YK™XÎŽ›™]Ê
JNÂˆZWÙœ˜[Y\È
ÏHNÂˆX^ÝZWÙœ˜[YWÛœÈHX^ÝZWÙœ˜[YWÛœË›X^
œ˜[YWÜÝ\Y™[\ÙY

K˜\×Û˜[›ÜÊ
JNÂˆBˆ][\ÙYHÝ\Y™[\ÙY

NÂˆ\ÜÙ\Jˆ\œÝ]\ËœÝ\×ÝÚ]
‘ÔTSSTÔ•RSQ0­ÈŠKˆžßH‹ˆ\œÝ]\Âˆ
NÂˆ\ÜÙ\Ù\HJ\˜Ø\ÙK˜XÝ]™WØÚ\ÚYÜšYÚ[˜[ØÚ\ÚY
NÂˆ\ÜÙ\Ù\HJ\˜Ø\ÙK™[]Y\Ë›[Š
KÜšYÚ[˜[Ù[]WØÛÝ[
NÂˆ\ÜÙ\Ù\HJ\˜Ø\ÙK›[šÜË›[Š
KÜšYÚ[˜[Û[š×ØÛÝ[
NÂˆYˆXÙ™ÈJXY×Ø\ÜÙ\[ÛœÊHÂˆ\ÜÙ\JˆX^ÝZWÙœ˜[YWÛœÈM—ÍÌÌˆ™˜Z[YÜ˜\S[\ÜRHœ˜[YHÛÚÈßHœÈ‹ˆX^ÝZWÙœ˜[YWÛœÂˆ
NÂˆBˆ\š[ˆJˆ‘ÔTSÕRWÕ•SÐUQÌLÈ[œ]Øž]\Ï^Ú[œ]Øž]\ßH™\Ù\™YÙ[]Y\Ï^ßH™\Ù\™YÛ[šÜÏ^ßH[\ÙYÛ\Ï^ßHZWÙœ˜[Y\Ï^ÝZWÙœ˜[Y\ßHX^ÝZWÙœ˜[YWÛ\Ï^Î‹ŒßH\œ›Ü^ßH‹ˆ\˜Ø\ÙK™[]Y\Ë›[Š
Kˆ\˜Ø\ÙK›[šÜË›[Š
Kˆ[\ÙY˜\×ÛZ[\Ê
KˆX^ÝZWÙœ˜[YWÛœÈ\ÈÈWÌÌŒˆ\œÝ]\Âˆ
NÂˆB‚ˆÖÝ\ÝBˆ›ˆ[ÞÛÚ[\ÜÝÛÜšÙ\—Ü™\Ü×ÜÛÝ\˜ÙWÝ˜[Y][Û—Ù\œ›Üœ×ÝÚ]Ý\™Ù]ØÚ\

HÂˆ]\™Ù]ØÚ\ÚYH]ZYŽ›™]×Ý

NÂˆ]ÛÜš×Ù\ˆBˆÝŽ™[ŽŽ[\Ù\Š
Kš›Ú[Š›Ü›X]J˜\˜Ú[›ÝX›ÛÚË^Û]ÛÜšÙ\‹^ßH‹]ZYŽ›™]×Ý

JJNÂˆÝŽ™œÎŽ˜Ü™X]WÙ\Š	ÛÜš×Ù\ŠK™^XÝ
˜Ü™X]H\ÛÛ]YÓÛÜšÙ\ˆ\™XÝÜžHŠNÂˆ][œ]Ü]HÛÜš×Ù\‹š›Ú[Š™ØÝ\Kž[ŠNÂˆ]Ý[\ÚY]Ü]HÛÜš×Ù\‹š›Ú[Š\ÝYžÛŠNÂˆÝŽ™œÎŽÜš]J	š[œ]Ü]ˆQÐÕTH[œ][œ]ÏˆŠBˆ™^XÝ
Üš]H™Z™XÝ[Ûˆš^\™HŠNÂˆÝŽ™œÎŽÜš]Jˆ	œÝ[\ÚY]Ü]ˆˆÛœÝ[\ÚY][œÎžÛIÚ‹ËÝÝÝËÌË›Ü™ËÌNNNKÖÓÕ˜[œÙ›Ü›IÈ™\œÚ[ÛIÌKŒ	ÈÏˆ‹ˆ
Bˆ™^XÝ
Üš]HÝ[\ÚY]š^\™HŠNÂˆ]™XÙZ]™\ˆHÝ\\ŽŽœÜ]Û—Þ[ÞÛÚ[\ÜÝÛÜšÙ\Šˆ[œ]Ü]×ÜÝš[™×ÛÜÜÞJ
Kš[×ÛÝÛ™Y

KˆÝ[\ÚY]Ü]×ÜÝš[™×ÛÜÜÞJ
Kš[×ÛÝÛ™Y

Kˆ\™Ù]ØÚ\ÚYˆ
Bˆ™^XÝ
˜˜XÚÙÜ›Ý[™SÖÓÛÜšÙ\ˆÝ\ÈŠNÂˆ]
™XÙZ]™YØÚ\ÚY™\Ý[
HH™XÙZ]™\‚ˆœ™XÝ—Ý[Y[Ý]
ÝŽ[YNŽ‘\˜][ÛŽŽ™œ›ÛWÜÙXÜÊJJBˆ™^XÝ
˜˜XÚÙÜ›Ý[™ÛÜšÙ\ˆ™]\›œÈH™\Ý[ŠNÂˆ\ÜÙ\Ù\HJ™XÙZ]™YØÚ\ÚY\™Ù]ØÚ\ÚY
NÂˆ]\œ›ÜˆHX]Ú™\Ý[Âˆ\œŠ\œ›ÜŠHOˆ\œ›Ü‹ˆÚÊÊHOˆ[šXÈJ‘ÛÝ\˜ÙHØ\È[™^XÝYHXØÙ\YŠKˆNÂˆ\ÜÙ\J\œ›Ü‹˜ÛÛZ[œÊ™ØÝ[Y[\HXÛ\˜][ÛˆŠJNÂˆÝŽ™œÎŽœ™[[Ý™WÙ\—Ø[
	ÛÜš×Ù\ŠK™^XÝ
œ™[[Ý™H\ÛÛ]YÓÛÜšÙ\ˆ\™XÝÜžHŠNÂˆB‚ˆÖÝ\ÝBˆ›ˆÛÝ\˜ÙWÜØÛÜYØÛÛ›™XÝ[Û—ÚY×Ü™[XZ[—Ù\Ý[˜Ý

HÂˆ]XZÙWÛ[šÈHÛÝ\˜ÙNˆ	œÝŸÝ\\ŽŽ“[šÈÂˆœ›ÛNˆ]ZYŽ™œ›ÛWÝLLŽ
Œ
KˆÎˆ]ZYŽ™œ›ÛWÝLLŽ
ŒJKˆÛÛ›™XÝ[Û—ÚYˆœÚ\™YZY‹š[Ê
KˆX™[ˆ”ÒT‘Q‹š[Ê
Kˆ]NˆŒŒKLKLH‹š[Ê
KˆÛÛ™šY[˜ÙNˆ‹ˆ\™XÝYˆYKˆ›Ý\ÎˆÝš[™ÎŽ›™]Ê
KˆÛÝ\˜ÙWÛ›Ý\ÎˆÝš[™ÎŽ›™]Ê
KˆÛÝ\˜ÙWÜ™Y™\™[˜ÙNˆÝš[™ÎŽ›™]Ê
Kˆ[™Ù\ÝÜÛÝ\˜ÙNˆÛÛYJÛÝ\˜ÙKš[Ê
JKˆ]šX]\Îˆ™XÎŽ›™]Ê
KˆNÂˆ][šÜÈH™XÈVÛXZÙWÛ[šÊœÛÝ\˜ÙKXHŠKXZÙWÛ[šÊœÛÝ\˜ÙKXˆŠWNÂˆ]Ù[XÝYHÝ\\ŽŽœÙ[XÝYÛ[š×ÚY[]J	›[šÜËJK™^XÝ
œÙ[XÝY™XÛÜ™ŠNÂˆ\ÜÙ\Ù\HJÝ\\ŽŽœ™Yœ™\ÚYÛ[š×Ú[™^
	›[šÜË	œÙ[XÝY
KÛÛYJJJNÂˆB‚ˆÖÝ\ÝBˆ›ˆ˜]šYØ]Ü—Ü›Ú™XÝ[Û—ÛX\×Ø[›ÛX[Ý\×Ù[]Y\×Ø[™ØÛ\×ÛÙ™œØÜ™Y[—ÝšY]ÜÜÊ
HÂˆ][]HH^[Ý]Ù[]J™YÙH‹”T”ÓÓˆ‹˜[ÙJNÂˆ]X\HYÝZNŽ”™XÝŽ™œ›ÛWÛZ[—ÜÚ^™JYÝZNŽœÜÌŠLŒŒŒ
KYÝZNŽ™XÌŠLŒŒŒ
JNÂˆ]]]YÙHH[]NÂˆYÙKžHKŒŽÂˆYÙKžHHLŒŽÂˆ]]]Ý\ˆHYÙK˜ÛÛ™J
NÂˆÝ\‹žHMŒÂˆÝ\‹žHHL‹ŒÂˆ]ÛÛÜ™[˜]\ÈHÝ\\ŽŽÚ\ÛÛÜ™[˜]SX\Ž™›Ü—ØØ\ÙJ	œÝ\\ŽŽØ\ÙQš[HÂˆ[]Y\Îˆ™XÈVÙYÙK˜ÛÛ™J
KÝ\—Kˆ‹œÝ\\ŽŽ™[[×ØØ\ÙJ
BˆJNÂˆ]Ú[HÝ\\ŽŽ˜Ú\Û˜]šYØ]Ü—ÛX\ÜÚ[
	™YÙKX\ÛÛÜ™[˜]\ÊNÂˆ\ÜÙ\Ù\HJˆÚ[ˆYÝZNŽœÜÌŠˆX\›Y

H
ÈX\ÚY

H
ˆŽKˆX\Ü

H
ÈX\šZYÚ

H
ˆŒBˆ
Bˆ
NÂˆ]Ø[˜\ÈHYÝZNŽ”™XÝŽ™œ›ÛWÛZ[—ÜÚ^™JYÝZNŽœÜÌŠŒŒ
KYÝZNŽ™XÌŠLŒLŒ
JNÂˆ]šY]ÜÜBˆYÝZNŽ”™XÝŽ™œ›ÛWÛZ[—ÜÚ^™JYÝZNŽœÜÌŠLŒŒLŒ
KYÝZNŽ™XÌŠŒÌŒ
JNÂˆ]›Ú™XÝYHÝ\\ŽŽ˜Ú\Û˜]šYØ]Ü—ÝšY]ÜÜ
šY]ÜÜØ[˜\ËX\
NÂˆ\ÜÙ\Ù\HJ›Ú™XÝY›Y

KX\›Y

JNÂˆ\ÜÙ\J›Ú™XÝYœšYÚ

HHX\œšYÚ

JNÂˆ\ÜÙ\J›Ú™XÝYÜ

HHX\Ü

H	‰ˆ›Ú™XÝY˜›ÝÛJ
HHX\˜›ÝÛJ
JNÂˆB‚ˆÖÝ\ÝBˆ›ˆ˜]šYØ]Ü—Ù[]WÜØ[\WÚ\×Ø›Ý[™YØ[™Üš[Üš]^™\×ÜÙ[XÝ[ÛŠ
HÂˆ][]Y\Îˆ™XÏÏˆH
‹WÌ
Bˆ›X\
[™^Âˆ]]][]HH^[Ý]Ù[]J“˜]šYØ]Üˆš^\™H‹”T”ÓÓˆ‹˜[ÙJNÂˆ[]KšYH]ZYŽ™œ›ÛWÝLLŽ
[™^\ÈLLŽ
ÈJNÂˆ[]BˆJBˆ˜ÛÛXÝ

NÂˆ]Ù[XÝYÙ[]Y\ÈBˆÝŽ˜ÛÛXÝ[ÛœÎŽ’\ÚÙ]Ž™œ›ÛJÙ[]Y\ÖÌM×KšY[]Y\ÖÍÌKšYJNÂˆ]›ØÝ\×ÙÜ›Ý\HÝŽ˜ÛÛXÝ[ÛœÎŽ’\ÚÙ]Ž™œ›ÛJÙ[]Y\ÖÌŒ×KšY[]Y\ÖÍÎNNWKšYJNÂˆ]Ø[\HHÝ\\ŽŽ˜Ú\Û˜]šYØ]Ü—Ù[]WÜØ[\WÚ[™XÙ\Êˆ	™[]Y\Ëˆ	œÙ[XÝYÙ[]Y\ËˆÛÛYJ[]Y\ÖÍÎNNKšY
KˆÛÛYJ	™›ØÝ\×ÙÜ›Ý\
Kˆ
NÂˆ][]WÚ[™XÙ\ÎˆÝŽ˜ÛÛXÝ[ÛœÎŽ’\ÚX\ËÏˆH[]Y\Âˆš]\Š
Bˆ™[[Y\˜]J
Bˆ›X\

[™^[]J_
[]KšY[™^
JBˆ˜ÛÛXÝ

NÂˆ\ÜÙ\Ù\HJˆØ[\KˆÝ\\ŽŽ˜Ú\Û˜]šYØ]Ü—Ù[]WÜØ[\WÚ[™XÙ\×Ùœ›ÛWÙ[]WÚ[™XÙ\Êˆ[]Y\Ë›[Š
Kˆ	™[]WÚ[™XÙ\Ëˆ	œÙ[XÝYÙ[]Y\ËˆÛÛYJ[]Y\ÖÍÎNNKšY
KˆÛÛYJ	™›ØÝ\×ÙÜ›Ý\
Kˆ
Kˆ˜ØXÚYZ[™^Ø[\[™È™\Ù\™\ÈHØØ[‹X˜\ÙYš[Üš]H™\Ý[‚ˆ
NÂ‚ˆ\ÜÙ\Ù\HJØ[\K›[Š
KÝ\\ŽŽÒT•ÓU’QÐUÔ—ÑS•UWÔÐSTWÓSRU
NÂˆ\ÜÙ\Ù\HJˆØ[\KˆÝ\\ŽŽ˜Ú\Û˜]šYØ]Ü—Ù[]WÜØ[\WÚ[™XÙ\Êˆ	™[]Y\Ëˆ	œÙ[XÝYÙ[]Y\ËˆÛÛYJ[]Y\ÖÍÎNNKšY
KˆÛÛYJ	™›ØÝ\×ÙÜ›Ý\
Kˆ
Bˆ
NÂˆ›Üˆš[Üš]H[ˆÌMËŒËÌÎNNÎNNWHÂˆ\ÜÙ\JˆØ[\K˜š[˜\žWÜÙX\˜Ú
	œš[Üš]JKš\×ÛÚÊ
Kˆ›Z\ÜÚ[™ÈÜš[Üš]_H‚ˆ
NÂˆB‚ˆ][ÜÙ[XÝYˆÝŽ˜ÛÛXÝ[ÛœÎŽ’\ÚÙ]ÏˆBˆ[]Y\Ëš]\Š
K›X\
[]_[]KšY
K˜ÛÛXÝ

NÂˆ]Ù[XÝYÜØ[\HHÝ\\ŽŽ˜Ú\Û˜]šYØ]Ü—Ù[]WÜØ[\WÚ[™XÙ\Êˆ	™[]Y\Ëˆ	˜[ÜÙ[XÝYˆÛÛYJ[]Y\ÖÍÎNNWKšY
Kˆ›Û™Kˆ
NÂˆ\ÜÙ\Ù\HJˆÙ[XÝYÜØ[\KˆÝ\\ŽŽ˜Ú\Û˜]šYØ]Ü—Ù[]WÜØ[\WÚ[™XÙ\×Ùœ›ÛWÙ[]WÚ[™XÙ\Êˆ[]Y\Ë›[Š
Kˆ	™[]WÚ[™XÙ\Ëˆ	˜[ÜÙ[XÝYˆÛÛYJ[]Y\ÖÍÎNNWKšY
Kˆ›Û™Kˆ
Bˆ
NÂˆ\ÜÙ\Ù\HJˆÙ[XÝYÜØ[\K›[Š
KˆÝ\\ŽŽÒT•ÓU’QÐUÔ—ÑS•UWÔÐSTWÓSRUˆ
NÂˆ\ÜÙ\JÙ[XÝYÜØ[\K˜š[˜\žWÜÙX\˜Ú
	ÎNNJKš\×ÛÚÊ
JNÂ‚ˆ]ÛX[ÜØ[\HHÝ\\ŽŽ˜Ú\Û˜]šYØ]Ü—Ù[]WÜØ[\WÚ[™XÙ\Êˆ	™[]Y\ÖË‹ŒLKˆ	œÝŽ˜ÛÛXÝ[ÛœÎŽ’\ÚÙ]Ž›™]Ê
Kˆ›Û™Kˆ›Û™Kˆ
NÂˆ\ÜÙ\Ù\HJÛX[ÜØ[\K
‹ŒL
K˜ÛÛXÝŽ™XÏÏŠ
JNÂˆB‚ˆÖÝ\ÝBˆ›ˆÚ\Ù˜Y×Ý\]\×ÛÛ›WÜÙ[XÝYÝ[›ØÚÙYÙ[]Y\×Ø]Û\™ÙWÜØØ[J
HÂˆ][\]HH^[Ý]Ù[]J‘˜YÈÝ™\ÜÈ[]H‹”T”ÓÓˆ‹˜[ÙJNÂˆ][]Y\Îˆ™XÏÏˆH
‹ŒLÌ
Bˆ›X\
[™^[]HÂˆYˆ]ZYŽ™œ›ÛWÝLLŽ
NÌ
È[™^\ÈLLŽ
Kˆˆ[™^\ÈŒÌˆÈLÌŒˆNˆJ[™^\ÈŒÌŠHÈLÌŒˆÜÚ][Û—ÛØÚÙYˆ[™^OHNˆ‹[\]K˜ÛÛ™J
BˆJBˆ˜ÛÛXÝ

NÂˆ][]WÚ[™XÙ\ÎˆÝŽ˜ÛÛXÝ[ÛœÎŽ’\ÚX\ËÏˆH[]Y\Âˆš]\Š
Bˆ™[[Y\˜]J
Bˆ›X\

[™^[]J_
[]KšY[™^
JBˆ˜ÛÛXÝ

NÂˆ]Ù[XÝYHÝŽ˜ÛÛXÝ[ÛœÎŽ’\ÚÙ]Ž™œ›ÛJÂˆ[]Y\ÖÌM×KšYˆ[]Y\ÖÎNKšYˆ[]Y\ÖÎNWÎNNWKšYˆ]ZYŽ™œ›ÛWÝLLŽ
LLŽŽ“PV
KˆJNÂˆ]ÜšYÚ[œÈHÝ\\ŽŽ˜Ú\Ù˜Y×Ù[]WÛÜšYÚ[œÊ	™[]Y\Ë	™[]WÚ[™XÙ\Ë	œÙ[XÝY
NÂˆ\ÜÙ\Ù\HJÜšYÚ[œË›[Š
K‹›Z\ÜÚ[™È[™ØÚÙY[]Y\È\™H^ÛYYŠNÂˆ]]][Ý™YÙ[]Y\ÈH[]Y\ÎÂˆ][Ý™YHÝ\\ŽŽ˜\WØÚ\Ù˜Y×Ù[Jˆ	›]][Ý™YÙ[]Y\Ëˆ	™[]WÚ[™XÙ\Ëˆ	›ÜšYÚ[œËˆŒKˆLŒ‹ˆ
NÂˆ\ÜÙ\Ù\HJ[Ý™YŠNÂˆ›Üˆ[™^[ˆÌMËNWÎNNWHÂˆ\ÜÙ\Ù\HJ[Ý™YÙ[]Y\ÖÚ[™^Kž[™^\ÈŒÌˆÈLÌŒ
ÈŒJNÂˆ\ÜÙ\Ù\HJ[Ý™YÙ[]Y\ÖÚ[™^KžKJ[™^\ÈŒÌŠHÈLÌŒHŒŠNÂˆBˆ\ÜÙ\Ù\HJ[Ý™YÙ[]Y\ÖÎNKžNŒÈLÌŒ
NÂˆ\ÜÙ\Ù\HJ[Ý™YÙ[]Y\ÖÍLÌKžJNÂˆ\ÜÙ\Ù\HJ[Ý™YÙ[]Y\ÖÍLÌKžKLJNÂˆB‚ˆÖÝ\ÝBˆ›ˆ[œÙWÛ˜]šYØ]Ü—Ù\ØÛÜÙ\×ÜØ[\[™×Ú[—Ü›ÙXÝ[Û—ØÚ\ÝZJ
HÂˆ]]]Ø\ÙHHÝ\\ŽŽ™[[×ØØ\ÙJ
NÂˆØ\ÙK™[]Y\ÈH
‹ŒWÌŒJBˆ›X\
[™^Âˆ]]][]HH^[Ý]Ù[]J“˜]šYØ]ÜˆRHš^\™H‹”T”ÓÓˆ‹˜[ÙJNÂˆ[]KšYH]ZYŽ™œ›ÛWÝLLŽ
[™^\ÈLLŽ
ÈŒÌ
NÂˆ[]KžHŒH
È
[™^	HL
H\ÈŒÌˆ
ˆŒNÂˆ[]KžHHŒH
È
[™^ÈL
H\ÈŒÌˆ
ˆŒÍNÂˆ[]BˆJBˆ˜ÛÛXÝ

NÂˆØ\ÙK›[šÜË˜ÛX\Š
NÂˆ]]]\H\Ž˜]]ÛX][Û—ØÛÛ^
Ø\ÙK‹Ý\Û˜]šYØ]Ü‹\Ø[\Y]ZK˜Ø\ÙKšœÛÛˆŠNÂˆ\˜Ú\Ü[ˆHYÝZNŽ™XÌŠŒÌŒŒÌŒ
NÂˆ]ÛÛ^HYÝZNŽÛÛ^Ž™Y˜][

NÂˆ]]]œ˜[YHHYœ˜[YNŽ‘œ˜[YNŽ—Û™]×ÚÚ]\Ý

NÂˆ]Ú\\ÈH™[™\—ÚXY\Ü×Ø\Ùœ˜[YJ	˜ÛÛ^	›]]\	›]]œ˜[YKŒ™XÎŽ›™]Ê
JNÂˆ\ÜÙ\JˆÛÛXÝÚXY\Ü×Ý^Ê	œÚ\\ÊBˆš]\Š
Bˆ˜[žJ^^OH”‘TT’S‘ÈS”ÑHÒT•’QUø )ˆŠBˆ
NÂˆ]]][YHHŒÂˆ]Ú\\ÈBˆ™[™\—Ý[[Ù[œÙWØÚ\ÙÙ[ÛY]žWÜ™XYJ	˜ÛÛ^	›]]\	›]]œ˜[YK	›]][YJNÂˆ]š\ÚX›WÝ^HÛÛXÝÚXY\Ü×Ý^Ê	œÚ\\ÊNÂ‚ˆ\ÜÙ\Jˆš\ÚX›WÝ^ˆš]\Š
Bˆ˜[žJ^È^OH“U’QÐUÔˆ0­ÈÐSTQ0­ÈÓPÒÈÔˆQÈˆJBˆ
NÂˆ\ÜÙ\Ù\HJ\˜Ø\ÙK™[]Y\Ë›[Š
KWÌŒJNÂˆ\ÜÙ\Ù\HJˆÝ\\ŽŽ˜Ú\Û˜]šYØ]Ü—Ù[]WÜØ[\WÚ[™XÙ\Êˆ	˜\˜Ø\ÙK™[]Y\Ëˆ	˜\œÙ[XÝYÙ[]Y\Ëˆ\œÙ[XÝYˆ\˜Ú\Ù›ØÝ\×ÙÜ›Ý\˜\×Ü™YŠ
Kˆ
Bˆ›[Š
KˆÝ\\ŽŽÒT•ÓU’QÐUÔ—ÑS•UWÔÐSTWÓSRUˆ
NÂˆBŸB
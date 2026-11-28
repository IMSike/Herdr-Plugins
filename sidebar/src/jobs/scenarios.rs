//! Scenario bench of the pane jobs: real process trees, played once without
//! the plugin, then with it, and compared. What a process does without the
//! jobs (start, leave its job, end with its parent, outlive it), it must do
//! with them: that is the one rule the jobs may never break, a wrong figure
//! being the lesser harm.
//!
//! A scenario is a tree of actors, each this test program started again as
//! the `actor` test, which plays the script written for its label: start
//! another actor (in its job, outside it as Claude Code starts its commands,
//! or in a job of its own that ends its processes with it, as libuv, so
//! every Node, does), wait for the test's signal, use CPU, end. The tree's
//! root stands for the pane's shell. Windows starts it (WMI), not this
//! test: `cargo test` runs in a job, which a shell started from here would
//! be in, and a pane whose shell is in a job gets none.
//!
//! The bench reads Windows with declarations of its own, not those of the
//! code it judges, and only calls what a run calls: `open_or_create`,
//! `open`, `read`, `renest`.
//!
//! A defect found by a review comes here first, as a scenario that fails,
//! then is fixed. What the jobs are known to change is written as a test
//! too (`a_command_out_of_its_job_cannot_leave_it_again_before_a_tick`).

use std::collections::HashMap;
use std::os::windows::io::AsRawHandle;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use super::{JobReading, PaneJobs, inner_name, outer_name, start_time};
use crate::usage::Shell;

/// Windows, as the bench reads and sets it.
mod sys {
    use std::ffi::c_void;

    pub type Raw = *mut c_void;

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn CreateJobObjectW(attributes: *mut c_void, name: *const u16) -> Raw;
        fn OpenJobObjectW(access: u32, inherit: i32, name: *const u16) -> Raw;
        fn SetInformationJobObject(job: Raw, class: i32, info: *mut c_void, len: u32) -> i32;
        fn AssignProcessToJobObject(job: Raw, process: Raw) -> i32;
        fn IsProcessInJob(process: Raw, job: Raw, result: *mut i32) -> i32;
        fn OpenProcess(access: u32, inherit: i32, pid: u32) -> Raw;
        fn WaitForSingleObject(handle: Raw, ms: u32) -> u32;
        fn TerminateProcess(process: Raw, code: u32) -> i32;
        fn CloseHandle(handle: Raw) -> i32;
        fn GetLastError() -> u32;
    }

    pub const BREAKAWAY_OK: u32 = 0x0800;
    /// The limits of the job libuv keeps its child processes in: they end
    /// with it, and what they start is outside it.
    pub const LIBUV: u32 = BREAKAWAY_OK | 0x1000 | 0x0400 | 0x2000;
    const JOB_OBJECT_QUERY: u32 = 0x0004;
    /// Terminate, set quota, query limited information, synchronize.
    const PROCESS_ACCESS: u32 = 0x0001 | 0x0100 | 0x1000 | 0x0010_0000;
    const EXTENDED_LIMIT_INFORMATION: i32 = 9;
    const WAIT_TIMEOUT: u32 = 258;

    fn wide(text: &str) -> Vec<u16> {
        text.encode_utf16().chain([0]).collect()
    }

    pub struct Process(Raw);

    impl Process {
        pub fn open(pid: u32) -> Option<Self> {
            // SAFETY: no pointer.
            let handle = unsafe { OpenProcess(PROCESS_ACCESS, 0, pid) };
            (!handle.is_null()).then_some(Self(handle))
        }

        pub fn raw(&self) -> Raw {
            self.0
        }

        pub fn alive(&self) -> bool {
            // SAFETY: an open handle.
            unsafe { WaitForSingleObject(self.0, 0) == WAIT_TIMEOUT }
        }

        pub fn kill(&self) {
            // SAFETY: an open handle.
            unsafe { TerminateProcess(self.0, 1) };
        }

        pub fn in_a_job(&self) -> bool {
            self.in_job(std::ptr::null_mut())
        }

        fn in_job(&self, job: Raw) -> bool {
            let mut result = 0;
            // SAFETY: an open handle, a job's or none, an i32 to write to.
            let ok = unsafe { IsProcessInJob(self.0, job, &mut result) };
            ok != 0 && result != 0
        }
    }

    impl Drop for Process {
        fn drop(&mut self) {
            // SAFETY: a handle this process opened.
            unsafe { CloseHandle(self.0) };
        }
    }

    pub struct Job(Raw);

    impl Job {
        /// A new job with these limits, named or not.
        pub fn create(name: Option<&str>, limits: u32) -> Self {
            let name = name.map(wide);
            let name = name.as_ref().map_or(std::ptr::null(), |n| n.as_ptr());
            // SAFETY: default security; no name, or a NUL-terminated one.
            let handle = unsafe { CreateJobObjectW(std::ptr::null_mut(), name) };
            assert!(!handle.is_null(), "job not created");
            // JOBOBJECT_EXTENDED_LIMIT_INFORMATION, 144 bytes, of which only
            // the limit flags, 16 bytes in, are set.
            let mut info = [0u64; 18];
            info[2] = u64::from(limits);
            // SAFETY: a buffer of the size given, for its class.
            let done = unsafe {
                SetInformationJobObject(
                    handle,
                    EXTENDED_LIMIT_INFORMATION,
                    info.as_mut_ptr().cast(),
                    size_of_val(&info) as u32,
                )
            };
            assert!(done != 0, "job limits not set");
            Self(handle)
        }

        pub fn open(name: &str) -> Option<Self> {
            let name = wide(name);
            // SAFETY: a NUL-terminated name.
            let handle = unsafe { OpenJobObjectW(JOB_OBJECT_QUERY, 0, name.as_ptr()) };
            (!handle.is_null()).then_some(Self(handle))
        }

        /// Puts the process in the job; `Err` holds Windows' error code.
        pub fn assign(&self, process: Raw) -> Result<(), u32> {
            // SAFETY: two open handles; no pointer.
            unsafe {
                if AssignProcessToJobObject(self.0, process) == 0 {
                    return Err(GetLastError());
                }
            }
            Ok(())
        }

        pub fn holds(&self, process: &Process) -> bool {
            process.in_job(self.0)
        }
    }

    impl Drop for Job {
        fn drop(&mut self) {
            // SAFETY: a handle this process opened.
            unsafe { CloseHandle(self.0) };
        }
    }
}

use sys::{Job, Process};

/// The folder of the scenario an actor plays in, and the actor's label.
const DIR: &str = "HERDR_SIDEBAR_SCENARIO_DIR";
const LABEL: &str = "HERDR_SIDEBAR_SCENARIO_ACTOR";
/// The file that ends every actor of a scenario.
const STOP: &str = "stop";
/// An actor the test forgot ends by itself.
const LIFETIME: Duration = Duration::from_secs(120);
/// How long the test waits for what must happen.
const PATIENCE: Duration = Duration::from_secs(30);
const CREATE_BREAKAWAY_FROM_JOB: u32 = 0x0100_0000;

/// The `actor` test's name, as the test program takes it.
fn actor_test() -> String {
    let module = module_path!().split_once("::").map_or("", |(_, path)| path);
    format!("{module}::actor")
}

/// Writes a file of the scenario at once: a reader sees all of it or none.
fn put(dir: &Path, name: &str, content: &str) {
    let draft = dir.join(format!("{name}.{}.tmp", std::process::id()));
    std::fs::write(&draft, content).unwrap();
    std::fs::rename(draft, dir.join(name)).unwrap();
}

/// An actor of a scenario: this test program, started by the scenario with
/// its folder and a label. Run by `cargo test` itself, it does nothing.
#[test]
fn actor() {
    let (Ok(dir), Ok(label)) = (std::env::var(DIR), std::env::var(LABEL)) else {
        return;
    };
    act(Path::new(&dir), &label);
    std::process::exit(0);
}

/// Plays the script `<label>.script`, one step per line, then waits for the
/// scenario's end:
/// - `wait <signal>`: until the test gives the signal;
/// - `spawn plain|breakaway|uv|job <label>`: starts an actor, in this
///   one's job, outside it, in the job this actor keeps as libuv does, or
///   in a job this actor keeps without being in it (see `job_of_its_own`); tells
///   the test with `<label>.spawned`, or `<label>.err` and why, and with
///   `<label>.loose` when the actor started but its parent's own job
///   refused it;
/// - `run <label>`: starts the program `<label>.run` names, with its
///   arguments, one per line, in this actor's job; the program tells its
///   pid itself (`<label>.pid`);
/// - `burn <ms>`: uses one core that long;
/// - `exit`.
fn act(dir: &Path, label: &str) {
    let born = Instant::now();
    // Its folder gone, the scenario is over too.
    let over = || !dir.exists() || dir.join(STOP).exists() || born.elapsed() > LIFETIME;
    put(
        dir,
        &format!("{label}.pid"),
        &std::process::id().to_string(),
    );
    let script = std::fs::read_to_string(dir.join(format!("{label}.script"))).unwrap_or_default();
    // Kept until this actor ends, which ends the processes in it.
    let mut own_job = None;
    for step in script.lines() {
        match step.split_whitespace().collect::<Vec<_>>()[..] {
            ["wait", signal] => {
                while !dir.join(signal).exists() {
                    if over() {
                        return;
                    }
                    std::thread::sleep(Duration::from_millis(10));
                }
            }
            ["spawn", how, child] => {
                let flags = match how {
                    "breakaway" => CREATE_BREAKAWAY_FROM_JOB,
                    _ => 0,
                };
                let started = Command::new(std::env::current_exe().unwrap())
                    .args([&actor_test(), "--exact", "--nocapture"])
                    .env(LABEL, child)
                    .stdin(Stdio::null())
                    .stdout(Stdio::null())
                    .stderr(Stdio::null())
                    .creation_flags(flags)
                    .spawn()
                    .map_err(|e| format!("error {}", e.raw_os_error().unwrap_or(0)));
                match started {
                    Ok(process) => {
                        // As libuv, which goes on when its job is refused.
                        if matches!(how, "uv" | "job")
                            && let Err(e) = own_job
                                .get_or_insert_with(|| job_of_its_own(how == "uv"))
                                .assign(process.as_raw_handle())
                        {
                            put(dir, &format!("{child}.loose"), &format!("error {e}"));
                        }
                        put(dir, &format!("{child}.spawned"), "");
                    }
                    Err(e) => put(dir, &format!("{child}.err"), &e),
                }
            }
            ["run", program] => {
                let line = std::fs::read_to_string(dir.join(format!("{program}.run"))).unwrap();
                let mut words = line.lines();
                let started = Command::new(words.next().unwrap())
                    .args(words)
                    .stdin(Stdio::null())
                    .stdout(Stdio::null())
                    .stderr(Stdio::null())
                    .spawn();
                match started {
                    Ok(_) => put(dir, &format!("{program}.spawned"), ""),
                    Err(e) => put(dir, &format!("{program}.err"), &e.to_string()),
                }
            }
            ["burn", ms] => {
                let until = Instant::now() + Duration::from_millis(ms.parse().unwrap());
                while Instant::now() < until {
                    std::hint::black_box(0u64);
                }
            }
            ["exit"] => return,
            _ => {}
        }
    }
    while !over() {
        std::thread::sleep(Duration::from_millis(50));
    }
}

/// The job a Node keeps: from its first child process on, the Node is in
/// it too (measured with Node 24, which
/// `a_real_node_under_an_agent_s_command_keeps_its_own_job_for_its_processes`
/// plays).
///
/// A program may also keep its child processes in a job it is not in
/// itself (`joined` false).
fn job_of_its_own(joined: bool) -> Job {
    let job = Job::create(None, sys::LIBUV);
    if joined {
        let me = Process::open(std::process::id()).unwrap();
        // Refused or not, the actor goes on, as libuv does.
        let _ = job.assign(me.raw());
    }
    job
}

/// Waits for `ready` to give something.
fn until<T>(what: &str, mut ready: impl FnMut() -> Option<T>) -> T {
    let start = Instant::now();
    loop {
        if let Some(value) = ready() {
            return value;
        }
        assert!(start.elapsed() < PATIENCE, "{what} : rien après 30 s");
        std::thread::sleep(Duration::from_millis(10));
    }
}

/// The plugin, for one play of a scenario.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Plugin {
    /// Not installed: what the processes do by themselves.
    Absent,
    /// `jobs = false`.
    Off,
    /// `jobs = true`.
    On,
}

/// What an earlier run left of a pane's jobs.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Left {
    /// Both jobs made, the shell in neither.
    JobsOnly,
    /// The shell in the outer job only.
    ShellInOuter,
}

/// One play of a scenario: a pane's process tree, and the plugin's runs on
/// its shell.
struct Pane {
    dir: PathBuf,
    plugin: Plugin,
    shell: Shell,
    processes: HashMap<String, Process>,
    /// Jobs of the pane the play made itself, held as its shell would.
    left: Vec<Job>,
    /// What the processes did, in order: what two plays are compared on.
    trace: Vec<String>,
}

impl Pane {
    /// Starts the scenario's root, the `shell` actor, outside every job.
    fn start(name: &str, plugin: Plugin, scripts: &[(&str, &str)]) -> Self {
        let dir = std::env::temp_dir().join(format!(
            "herdr-sidebar-scenario-{}-{name}-{plugin:?}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        for (label, script) in scripts {
            put(&dir, &format!("{label}.script"), script);
        }
        // WMI gives the root neither this test's environment nor its job.
        let batch = format!(
            "@chcp 65001 >nul\r\n@set \"{DIR}={}\"\r\n@set \"{LABEL}=shell\"\r\n@\"{}\" {} --exact --nocapture >nul 2>&1\r\n",
            dir.display(),
            std::env::current_exe().unwrap().display(),
            actor_test(),
        )
        .replace('%', "%%");
        put(&dir, "shell.cmd", &batch);
        let started = Command::new("powershell.exe")
            .args(["-NoProfile", "-NonInteractive", "-Command"])
            .arg(
                "exit (Invoke-CimMethod -ClassName Win32_Process -MethodName Create \
                 -Arguments @{CommandLine=$env:HERDR_SIDEBAR_SCENARIO_ROOT}).ReturnValue",
            )
            .env(
                "HERDR_SIDEBAR_SCENARIO_ROOT",
                format!("cmd.exe /d /c \"\"{}\"\"", dir.join("shell.cmd").display()),
            )
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .status()
            .unwrap();
        assert!(started.success(), "WMI n'a pas lancé le shell du scénario");
        let mut pane = Self {
            dir,
            plugin,
            shell: Shell {
                terminal_id: "scenario".into(),
                pid: 0,
                start_time: 0,
            },
            processes: HashMap::new(),
            left: Vec::new(),
            trace: Vec::new(),
        };
        let pid = pane.meet("shell");
        pane.shell.pid = pid;
        pane.shell.start_time = start_time(pid).unwrap();
        assert!(
            !pane.process("shell").in_a_job(),
            "le shell du scénario est dans un job : le banc ne peut rien comparer ici"
        );
        pane
    }

    /// Opens the actor once it tells its pid.
    fn meet(&mut self, label: &str) -> u32 {
        let file = self.dir.join(format!("{label}.pid"));
        let pid = until(label, || std::fs::read_to_string(&file).ok()?.parse().ok());
        let process = Process::open(pid).unwrap_or_else(|| panic!("{label} : pid {pid} fermé"));
        self.processes.insert(label.into(), process);
        pid
    }

    fn process(&self, label: &str) -> &Process {
        &self.processes[label]
    }

    /// Gives the actors a signal their scripts wait for.
    fn signal(&self, name: &str) {
        put(&self.dir, name, "");
    }

    /// Whether the actor started, as the one that starts it tells; traced.
    fn starts(&mut self, label: &str) -> bool {
        let (spawned, failed) = (
            self.dir.join(format!("{label}.spawned")),
            self.dir.join(format!("{label}.err")),
        );
        let outcome = until(label, || {
            if spawned.exists() {
                return Some(Ok(()));
            }
            std::fs::read_to_string(&failed).ok().map(Err)
        });
        let started = outcome.is_ok();
        match outcome {
            Ok(()) => {
                self.meet(label);
                let loose = std::fs::read_to_string(self.dir.join(format!("{label}.loose")));
                self.trace.push(match loose {
                    Ok(why) => format!("{label} starts, out of its parent's own job: {why}"),
                    Err(_) => format!("{label} starts"),
                });
            }
            Err(why) => self.trace.push(format!("{label} does not start: {why}")),
        }
        started
    }

    /// Whether the actor ends, within a few seconds; traced.
    fn ends(&mut self, label: &str) {
        if self.unmet(label) {
            return;
        }
        let start = Instant::now();
        while self.process(label).alive() && start.elapsed() < Duration::from_secs(5) {
            std::thread::sleep(Duration::from_millis(10));
        }
        let ended = !self.process(label).alive();
        self.trace.push(format!("{label} ends: {ended}"));
    }

    /// Whether the actor still runs, once what just happened has had the
    /// time to end it; traced.
    fn survives(&mut self, label: &str) {
        if self.unmet(label) {
            return;
        }
        std::thread::sleep(Duration::from_millis(300));
        let alive = self.process(label).alive();
        self.trace.push(format!("{label} survives: {alive}"));
    }

    /// Traces an actor that never started, which nothing more is asked of.
    fn unmet(&mut self, label: &str) -> bool {
        let unmet = !self.processes.contains_key(label);
        if unmet {
            self.trace.push(format!("{label} never started"));
        }
        unmet
    }

    fn kill(&self, label: &str) {
        self.process(label).kill();
    }

    /// Leaves the pane's jobs as a run stopped midway would.
    fn leave(&mut self, state: Left) {
        if self.plugin == Plugin::Absent {
            return;
        }
        let outer = Job::create(Some(&outer_name(&self.shell)), 0);
        let inner = Job::create(Some(&inner_name(&self.shell)), sys::BREAKAWAY_OK);
        if state == Left::ShellInOuter {
            outer.assign(self.process("shell").raw()).unwrap();
        }
        self.left.extend([outer, inner]);
    }

    // The plugin's runs on this pane's shell, as `sidebar/src/main.rs` makes
    // them (`enroll`, and the jobs of a pane in `run`): to keep the same.

    /// `herdr-sidebar enroll`, at `pane.created`.
    fn enroll(&self) {
        if self.plugin == Plugin::On {
            let _ = PaneJobs::open_or_create(&self.shell);
        }
    }

    /// `herdr-sidebar tick`, on time: what it counts of the pane's jobs.
    fn tick(&self) -> Option<JobReading> {
        let jobs = match self.plugin {
            Plugin::Absent => None,
            Plugin::Off => PaneJobs::open(&self.shell),
            Plugin::On => PaneJobs::open_or_create(&self.shell),
        };
        let reading = jobs.as_ref().and_then(PaneJobs::read);
        if let (Some(jobs), Some(reading)) = (&jobs, &reading) {
            jobs.renest(reading);
        }
        reading.filter(|_| self.plugin == Plugin::On)
    }

    /// With `jobs = true`, the pane's jobs must count these actors now.
    fn counts(&self, labels: &[&str]) {
        if self.plugin != Plugin::On {
            return;
        }
        let reading = PaneJobs::open(&self.shell)
            .and_then(|jobs| jobs.read())
            .expect("les jobs du pane ne se lisent pas");
        let outer = Job::open(&outer_name(&self.shell)).unwrap();
        for label in labels {
            assert!(
                outer.holds(self.process(label)),
                "{label} n'est pas dans le job externe"
            );
            let pid = until(label, || {
                let file = self.dir.join(format!("{label}.pid"));
                std::fs::read_to_string(file).ok()?.parse::<u32>().ok()
            });
            assert!(reading.members.contains(&pid), "{label} n'est pas compté");
        }
    }

    /// Whether the actor is in the pane's inner job.
    fn in_inner(&self, label: &str) -> bool {
        Job::open(&inner_name(&self.shell)).is_some_and(|job| job.holds(self.process(label)))
    }

    /// Whether the pane has jobs.
    fn has_jobs(&self) -> bool {
        Job::open(&outer_name(&self.shell)).is_some()
            || Job::open(&inner_name(&self.shell)).is_some()
    }
}

impl Drop for Pane {
    fn drop(&mut self) {
        let _ = std::fs::write(self.dir.join(STOP), "");
        for process in self.processes.values() {
            process.kill();
        }
        self.processes.clear();
        self.left.clear();
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

/// Plays the scenario without the plugin, with `jobs = false` and with
/// `jobs = true`: the processes must do the same in all three, and
/// `jobs = false` must give the pane no job.
fn same_with_and_without(name: &str, scripts: &[(&str, &str)], play: impl Fn(&mut Pane)) {
    let traces = [Plugin::Absent, Plugin::Off, Plugin::On].map(|plugin| {
        let mut pane = Pane::start(name, plugin, scripts);
        play(&mut pane);
        if plugin == Plugin::Off && pane.left.is_empty() {
            assert!(!pane.has_jobs(), "jobs = false a donné des jobs au pane");
        }
        // Shown when the test fails.
        println!("{plugin:?}: {:?}", pane.trace);
        std::mem::take(&mut pane.trace)
    });
    assert!(!traces[0].is_empty());
    assert_eq!(
        traces[0], traces[1],
        "jobs = false change ce que font les processus"
    );
    assert_eq!(
        traces[0], traces[2],
        "jobs = true change ce que font les processus"
    );
}

/// An agent that starts its commands outside its job, as Claude Code does,
/// and a command that starts a server the same way.
const AGENT: &[(&str, &str)] = &[
    ("shell", "wait go\nspawn plain agent"),
    ("agent", "wait a1\nspawn breakaway command"),
    (
        "command",
        "wait c1\nspawn breakaway server\nwait c2\nspawn breakaway second",
    ),
];

#[test]
fn an_agent_s_commands_start_and_are_counted_their_parents_gone_or_not() {
    same_with_and_without("agent", AGENT, |pane| {
        pane.enroll();
        pane.signal("go");
        pane.starts("agent");
        pane.signal("a1");
        pane.starts("command");
        pane.counts(&["shell", "agent", "command"]);
        pane.tick();
        pane.signal("c1");
        pane.starts("server");
        pane.tick();
        pane.signal("c2");
        pane.starts("second");
        pane.counts(&["server", "second"]);
        // Its parents gone, the server is still the pane's.
        pane.kill("command");
        pane.kill("agent");
        pane.ends("command");
        pane.tick();
        pane.survives("server");
        pane.survives("shell");
        pane.counts(&["shell", "server"]);
    });
}

/// Jobs a run made and stopped before the shell joined them: the next run
/// puts it in the outer one first, so that what leaves the inner one is
/// still counted.
#[test]
fn jobs_left_without_their_shell_count_what_leaves_the_inner_one() {
    let mut pane = Pane::start("left-agent", Plugin::On, AGENT);
    pane.leave(Left::JobsOnly);
    pane.tick();
    pane.signal("go");
    pane.starts("agent");
    pane.signal("a1");
    assert!(pane.starts("command"));
    pane.counts(&["shell", "agent", "command"]);
}

/// The known cost of the jobs (ADR 0014): out of the inner job, a process
/// cannot start another outside its job until a `tick` puts it back.
#[test]
fn a_command_out_of_its_job_cannot_leave_it_again_before_a_tick() {
    let mut pane = Pane::start("limit", Plugin::On, AGENT);
    pane.enroll();
    pane.signal("go");
    pane.starts("agent");
    pane.signal("a1");
    pane.starts("command");
    pane.signal("c1");
    assert!(!pane.starts("server"));
    pane.tick();
    pane.signal("c2");
    assert!(pane.starts("second"));
    assert_eq!(
        pane.trace,
        [
            "agent starts",
            "command starts",
            "server does not start: error 5",
            "second starts"
        ]
    );
}

/// A Node: its child processes are in a job of its own and end with it;
/// what they start is outside that job, and outlives it.
const NODE: &[(&str, &str)] = &[
    ("shell", "wait go\nspawn plain node"),
    (
        "node",
        "wait n1\nspawn uv child\nwait n2\nspawn uv later\nwait n3\nexit",
    ),
    ("child", "wait c1\nspawn plain grandchild"),
];

/// The Node scenario; `jobs_come` gives the pane its jobs, when the pane is
/// made (`false`) or once the Node and its child run (`true`).
fn node(pane: &mut Pane, jobs_come: impl Fn(&mut Pane, bool)) {
    jobs_come(pane, false);
    pane.signal("go");
    pane.starts("node");
    pane.signal("n1");
    pane.starts("child");
    jobs_come(pane, true);
    pane.tick();
    pane.signal("c1");
    pane.starts("grandchild");
    pane.tick();
    pane.signal("n2");
    pane.starts("later");
    pane.tick();
    pane.signal("n3");
    pane.ends("node");
    pane.ends("child");
    pane.ends("later");
    pane.tick();
    pane.survives("grandchild");
    pane.survives("shell");
}

#[test]
fn a_node_s_processes_end_and_live_as_without_jobs() {
    same_with_and_without("node", NODE, |pane| {
        node(pane, |pane, running| {
            if !running {
                pane.enroll();
            }
        });
        pane.counts(&["shell", "grandchild"]);
    });
}

#[test]
fn a_node_already_running_keeps_its_own_job_for_its_processes() {
    same_with_and_without("node-first", NODE, |pane| {
        node(pane, |pane, running| {
            if running {
                pane.enroll();
            }
        });
    });
}

/// A Node started by an agent's command, itself started outside its job:
/// the Node's first child process starts before the `tick` that puts the
/// Node back in the inner job, its next one after.
#[test]
fn a_node_under_an_agent_s_command_keeps_its_own_job_for_its_processes() {
    let scripts = &[
        (
            "shell",
            "wait go
spawn plain agent",
        ),
        (
            "agent",
            "wait a1
spawn breakaway command",
        ),
        (
            "command",
            "wait c1
spawn plain node",
        ),
        (
            "node",
            "wait n1
spawn uv child
wait n2
spawn uv later
wait n3
exit",
        ),
    ];
    same_with_and_without("agent-node", scripts, |pane| {
        pane.enroll();
        pane.signal("go");
        pane.starts("agent");
        pane.signal("a1");
        pane.starts("command");
        pane.signal("c1");
        pane.starts("node");
        pane.signal("n1");
        pane.starts("child");
        pane.tick();
        pane.signal("n2");
        pane.starts("later");
        pane.signal("n3");
        pane.ends("node");
        pane.ends("child");
        pane.ends("later");
        pane.survives("shell");
    });
}

/// An open defect, found by this bench (2026-11-28), to fix or to accept in
/// ADR 0014: a program that keeps its child processes in a job it is not
/// in itself, started by an agent's command. The `tick` puts it back in
/// the inner job, where its own job, nested in the outer one, is not: its
/// next child process is refused by its job (error 5), and no longer ends
/// with it. A Node is not such a program (it is in its own job).
#[test]
#[ignore = "open defect: renest takes a program away from the job it keeps"]
fn a_program_under_an_agent_s_command_goes_on_filling_the_job_it_keeps() {
    let scripts = &[
        (
            "shell",
            "wait go
spawn plain agent",
        ),
        (
            "agent",
            "wait a1
spawn breakaway command",
        ),
        (
            "command",
            "wait c1
spawn plain program",
        ),
        (
            "program",
            "wait p1
spawn job child
wait p2
spawn job later
wait p3
exit",
        ),
    ];
    same_with_and_without("agent-program", scripts, |pane| {
        pane.enroll();
        pane.signal("go");
        pane.starts("agent");
        pane.signal("a1");
        pane.starts("command");
        pane.signal("c1");
        pane.starts("program");
        pane.signal("p1");
        pane.starts("child");
        pane.tick();
        pane.signal("p2");
        pane.starts("later");
        pane.signal("p3");
        pane.ends("program");
        pane.ends("child");
        pane.ends("later");
        pane.survives("shell");
    });
}

/// A Node under an agent's command, with a real Node, which must be on the
/// `PATH`: what the `uv` actors stand for.
#[test]
#[ignore = "needs Node on the PATH"]
fn a_real_node_under_an_agent_s_command_keeps_its_own_job_for_its_processes() {
    const PROGRAM: &str = r"
const fs = require('fs'), path = require('path'), { spawn } = require('child_process');
const dir = process.env.HERDR_SIDEBAR_SCENARIO_DIR;
const put = (name, text) => {
  fs.writeFileSync(path.join(dir, name + '.tmp'), String(text));
  fs.renameSync(path.join(dir, name + '.tmp'), path.join(dir, name));
};
const wait = (name, then) => {
  const timer = setInterval(() => {
    if (fs.existsSync(path.join(dir, name))) { clearInterval(timer); then(); }
  }, 10);
};
const child = (label) => {
  const started = spawn('ping', ['-n', '100', '127.0.0.1'], { stdio: 'ignore' });
  put(label + '.pid', started.pid);
  put(label + '.spawned', '');
};
put('node.pid', process.pid);
wait('n1', () => { child('child'); wait('n2', () => { child('later'); wait('n3', () => process.exit(0)); }); });
";
    let node = std::env::var_os("PATH")
        .and_then(|path| {
            std::env::split_paths(&path)
                .map(|dir| dir.join("node.exe"))
                .find(|exe| exe.is_file())
        })
        .expect("node.exe introuvable dans le PATH");
    let scripts = &[
        (
            "shell",
            "wait go
spawn plain agent",
        ),
        (
            "agent",
            "wait a1
spawn breakaway command",
        ),
        (
            "command",
            "wait c1
run node",
        ),
    ];
    same_with_and_without("agent-real-node", scripts, |pane| {
        put(&pane.dir, "node.js", PROGRAM);
        let program = pane.dir.join("node.js");
        put(
            &pane.dir,
            "node.run",
            &format!(
                "{}
{}",
                node.display(),
                program.display()
            ),
        );
        pane.enroll();
        pane.signal("go");
        pane.starts("agent");
        pane.signal("a1");
        pane.starts("command");
        pane.signal("c1");
        pane.starts("node");
        pane.signal("n1");
        pane.starts("child");
        pane.tick();
        pane.signal("n2");
        pane.starts("later");
        pane.signal("n3");
        pane.ends("node");
        pane.ends("child");
        pane.ends("later");
        pane.survives("shell");
    });
}

/// A run stopped midway left the pane's jobs half given; whatever the next
/// runs are (`jobs = false`, then `true` again), no process of the pane
/// ends for it, and none is in a job before the shell.
#[test]
fn a_run_stopped_midway_harms_nothing() {
    let play = |name: &str, plugin, state: Option<(Left, Plugin)>| {
        let mut pane = Pane::start(name, plugin, NODE);
        node(&mut pane, |pane, running| {
            let Some((left, first)) = state else {
                return;
            };
            if !running {
                pane.leave(left);
                let jobs = PaneJobs::open(&pane.shell).expect("jobs laissés non trouvés");
                // A job counts all the CPU its shell used before joining:
                // read before, it would add it at once.
                assert_eq!(jobs.read().is_some(), left == Left::ShellInOuter);
                pane.plugin = first;
                return;
            }
            pane.tick();
            if first == Plugin::Off {
                // Not the shell either: `jobs = false` puts it in no job.
                for label in ["shell", "node", "child"] {
                    assert!(
                        !pane.in_inner(label),
                        "{label} mis dans le job interne par un passage jobs = false ({left:?})"
                    );
                }
            }
            pane.plugin = Plugin::On;
            pane.tick();
            assert!(
                pane.in_inner("shell"),
                "shell hors du job interne ({left:?})"
            );
        });
        match state {
            // Started under a shell already in the outer job.
            Some((Left::ShellInOuter, _)) => pane.counts(&["shell", "grandchild"]),
            // The Node ran before its shell joined: its processes stay out.
            Some((Left::JobsOnly, _)) => pane.counts(&["shell"]),
            None => {}
        }
        std::mem::take(&mut pane.trace)
    };
    let alone = play("stopped", Plugin::Absent, None);
    for left in [Left::JobsOnly, Left::ShellInOuter] {
        for first in [Plugin::Off, Plugin::On] {
            let name = format!("stopped-{left:?}-{first:?}");
            assert_eq!(
                alone,
                play(&name, Plugin::On, Some((left, first))),
                "jobs laissés {left:?}, premier passage {first:?}"
            );
        }
    }
}

#[test]
fn a_shell_in_a_job_of_its_own_gets_none_and_its_job_does_the_same() {
    let scripts = &[("shell", "wait go\nspawn plain inside")];
    same_with_and_without("foreign", scripts, |pane| {
        // As a program that starts Herdr in a job of its own would.
        let foreign = Job::create(None, sys::LIBUV);
        foreign.assign(pane.process("shell").raw()).unwrap();
        pane.enroll();
        pane.tick();
        assert!(!pane.has_jobs(), "des jobs pour un shell déjà dans un job");
        pane.signal("go");
        pane.starts("inside");
        pane.tick();
        // Its job closed, the shell ends; what it started was outside it.
        drop(foreign);
        pane.ends("shell");
        pane.survives("inside");
    });
}

/// Jobs a run made, which the shell never joined before it went into a job
/// of its own: it is not put in them later either.
#[test]
fn a_shell_gone_into_a_job_of_its_own_does_not_join_the_jobs_left_for_it() {
    let scripts = &[(
        "shell",
        "wait go
spawn plain inside",
    )];
    same_with_and_without("foreign-later", scripts, |pane| {
        pane.leave(Left::JobsOnly);
        let foreign = Job::create(None, sys::LIBUV);
        foreign.assign(pane.process("shell").raw()).unwrap();
        pane.tick();
        pane.signal("go");
        pane.starts("inside");
        pane.tick();
        drop(foreign);
        pane.ends("shell");
        pane.survives("inside");
    });
}

#[test]
fn the_cpu_of_an_ended_process_is_counted_once() {
    let scripts = &[
        ("shell", "wait go\nspawn plain builder"),
        ("builder", "wait b1\nburn 500\nexit"),
    ];
    let mut pane = Pane::start("cpu", Plugin::On, scripts);
    pane.enroll();
    let before = pane.tick().unwrap().cpu_ms;
    pane.signal("go");
    pane.starts("builder");
    pane.signal("b1");
    pane.ends("builder");
    let after = pane.tick().unwrap().cpu_ms;
    assert!(
        after.saturating_sub(before) >= 200,
        "CPU du processus terminé non compté : {before} puis {after} ms"
    );
    let later = pane.tick().unwrap().cpu_ms;
    assert!(
        later.saturating_sub(after) < 200,
        "CPU compté deux fois : {after} puis {later} ms"
    );
}

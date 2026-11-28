//! Windows job objects: each pane's shell is put in a job, which every
//! process it starts from then on joins and stays in, its parent gone or
//! not, and which counts the CPU of the processes that already ended
//! (ADR 0014). The processes already running when the shell joins stay
//! out: a job of their own, if they keep one for their children, must go
//! on doing what it did.
//!
//! Two jobs per pane: the outer one, which counts, lets no process leave;
//! the inner one, nested in it, which the shell and what it starts are in,
//! lets them. A program that starts a process outside its job (Claude Code
//! does, for its commands) then leaves the inner job and stays in the outer
//! one: it starts, and it is counted. Each `tick` puts such a process back
//! in the inner job: in the outer one only, it could not do the same in
//! turn.
//!
//! The jobs are named after the shell, and their handles copied into the
//! shell, which keeps them, and their names, as long as it runs: the next
//! run opens them by name. Elsewhere than on Windows, there are none.

#[cfg(any(windows, test))]
use std::path::Path;

#[cfg(any(windows, test))]
use crate::usage::Shell;

/// What a pane's outer job counted, when the run read it.
#[cfg_attr(not(windows), allow(dead_code))]
pub struct JobReading {
    pub name: String,
    /// CPU time of every process that has been in the job, ended or not, in
    /// milliseconds (all cores).
    pub cpu_ms: u64,
    /// The processes in the job now, those of its nested jobs included.
    pub members: Vec<u32>,
}

/// The outer job of the pane whose shell is `shell`. The shell's start
/// time, its creation time on Windows, does not move.
#[cfg(any(windows, test))]
fn outer_name(shell: &Shell) -> String {
    format!("Local\\herdr-sidebar-{}-{}", shell.pid, shell.start_time)
}

/// The inner job, nested in the outer one.
#[cfg(any(windows, test))]
fn inner_name(shell: &Shell) -> String {
    format!("{}-i", outer_name(shell))
}

/// Whether the program `exe` is an MSYS2 or Cygwin one, as Git Bash's
/// `usr\bin\bash.exe`, or Git for Windows' `bin\bash.exe`, which starts
/// that one: its folder, or the `usr\bin` folder next to it, holds their
/// runtime.
#[cfg(any(windows, test))]
fn is_msys(exe: &Path) -> bool {
    let Some(dir) = exe.parent() else {
        return false;
    };
    [dir.to_path_buf(), dir.join("..").join("usr").join("bin")]
        .iter()
        .any(|dir| {
            ["msys-2.0.dll", "cygwin1.dll"]
                .iter()
                .any(|dll| dir.join(dll).is_file())
        })
}

#[cfg(windows)]
pub use windows::{PaneJobs, start_time};

#[cfg(not(windows))]
pub use other::{PaneJobs, start_time};

#[cfg(windows)]
mod windows {
    use std::collections::HashSet;
    use std::ffi::{OsString, c_void};
    use std::os::windows::ffi::OsStringExt;
    use std::path::PathBuf;

    use super::{JobReading, inner_name, is_msys, outer_name};
    use crate::usage::Shell;

    type Handle = *mut c_void;

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn CreateJobObjectW(attributes: *mut c_void, name: *const u16) -> Handle;
        fn OpenJobObjectW(access: u32, inherit: i32, name: *const u16) -> Handle;
        fn AssignProcessToJobObject(job: Handle, process: Handle) -> i32;
        fn SetInformationJobObject(job: Handle, class: i32, info: *mut c_void, len: u32) -> i32;
        fn QueryInformationJobObject(
            job: Handle,
            class: i32,
            info: *mut c_void,
            len: u32,
            returned: *mut u32,
        ) -> i32;
        fn IsProcessInJob(process: Handle, job: Handle, result: *mut i32) -> i32;
        fn OpenProcess(access: u32, inherit: i32, pid: u32) -> Handle;
        fn QueryFullProcessImageNameW(
            process: Handle,
            flags: u32,
            name: *mut u16,
            len: *mut u32,
        ) -> i32;
        fn GetProcessTimes(
            process: Handle,
            creation: *mut u64,
            exit: *mut u64,
            kernel: *mut u64,
            user: *mut u64,
        ) -> i32;
        fn GetCurrentProcess() -> Handle;
        fn DuplicateHandle(
            source_process: Handle,
            source: Handle,
            target_process: Handle,
            target: *mut Handle,
            access: u32,
            inherit: i32,
            options: u32,
        ) -> i32;
        fn CloseHandle(handle: Handle) -> i32;
        fn GetLastError() -> u32;
        fn SetLastError(code: u32);
    }

    const JOB_OBJECT_ASSIGN_PROCESS: u32 = 0x0001;
    const JOB_OBJECT_QUERY: u32 = 0x0004;
    const PROCESS_TERMINATE: u32 = 0x0001;
    const PROCESS_DUP_HANDLE: u32 = 0x0040;
    const PROCESS_SET_QUOTA: u32 = 0x0100;
    const PROCESS_QUERY_LIMITED_INFORMATION: u32 = 0x1000;
    /// What a pane's process is opened for: to put it in a job (set quota
    /// and terminate, which Windows asks for, though nothing is ended), to
    /// read its start time, its program and whether it is in a job.
    const PROCESS_ACCESS: u32 =
        PROCESS_SET_QUOTA | PROCESS_TERMINATE | PROCESS_QUERY_LIMITED_INFORMATION;
    const JOB_OBJECT_LIMIT_BREAKAWAY_OK: u32 = 0x0000_0800;
    const BASIC_ACCOUNTING_INFORMATION: i32 = 1;
    const BASIC_PROCESS_ID_LIST: i32 = 3;
    const EXTENDED_LIMIT_INFORMATION: i32 = 9;
    const ERROR_ALREADY_EXISTS: u32 = 183;
    /// The longest path Windows gives, in UTF-16 units.
    const MAX_PATH_UNITS: usize = 32_768;
    /// 100-nanosecond units in a millisecond, and in a second.
    const TICKS_PER_MS: i64 = 10_000;
    const TICKS_PER_SECOND: u64 = 10_000_000;
    /// Seconds from 1601, Windows' epoch, to 1970.
    const UNIX_EPOCH_SECONDS: u64 = 11_644_473_600;

    #[repr(C)]
    #[derive(Default)]
    struct BasicLimitInformation {
        per_process_user_time_limit: i64,
        per_job_user_time_limit: i64,
        limit_flags: u32,
        minimum_working_set_size: usize,
        maximum_working_set_size: usize,
        active_process_limit: u32,
        affinity: usize,
        priority_class: u32,
        scheduling_class: u32,
    }

    #[repr(C)]
    #[derive(Default)]
    struct ExtendedLimitInformation {
        basic: BasicLimitInformation,
        io_info: [u64; 6],
        process_memory_limit: usize,
        job_memory_limit: usize,
        peak_process_memory_used: usize,
        peak_job_memory_used: usize,
    }

    #[repr(C)]
    #[derive(Default)]
    struct BasicAccountingInformation {
        total_user_time: i64,
        total_kernel_time: i64,
        this_period_total_user_time: i64,
        this_period_total_kernel_time: i64,
        total_page_fault_count: u32,
        total_processes: u32,
        active_processes: u32,
        total_terminated_processes: u32,
    }

    // The layouts above, and the reading of the process list, are those of
    // 64-bit Windows, the only one the plugin is built for.
    const _: () = assert!(
        size_of::<usize>() == 8
            && size_of::<ExtendedLimitInformation>() == 144
            && size_of::<BasicAccountingInformation>() == 48
    );

    /// A kernel handle, closed when dropped.
    struct Owned(Handle);

    impl Owned {
        fn new(handle: Handle) -> Option<Self> {
            (!handle.is_null()).then_some(Self(handle))
        }
    }

    impl Drop for Owned {
        fn drop(&mut self) {
            // SAFETY: a handle this process opened and still owns.
            unsafe { CloseHandle(self.0) };
        }
    }

    fn wide(text: &str) -> Vec<u16> {
        text.encode_utf16().chain([0]).collect()
    }

    fn last_error() -> u32 {
        // SAFETY: no argument.
        unsafe { GetLastError() }
    }

    fn open_process(pid: u32, access: u32) -> Option<Owned> {
        // SAFETY: no pointer.
        Owned::new(unsafe { OpenProcess(access, 0, pid) })
    }

    /// Whether the process is in a job, whichever.
    fn in_a_job(process: &Owned) -> bool {
        let mut result = 0;
        // SAFETY: an open handle, no job (any), and an i32 to write to.
        let ok = unsafe { IsProcessInJob(process.0, std::ptr::null_mut(), &mut result) };
        ok != 0 && result != 0
    }

    /// The process's program.
    fn program(process: &Owned) -> Option<PathBuf> {
        let mut name = vec![0u16; MAX_PATH_UNITS];
        let mut len = name.len() as u32;
        // SAFETY: a buffer of `len` UTF-16 units, which the call updates.
        let done = unsafe { QueryFullProcessImageNameW(process.0, 0, name.as_mut_ptr(), &mut len) };
        name.truncate(len as usize);
        (done != 0).then(|| OsString::from_wide(&name).into())
    }

    /// When the process started, in seconds since 1970, as `sysinfo` tells.
    fn started_at(process: &Owned) -> Option<u64> {
        let (mut creation, mut exit, mut kernel, mut user) = (0, 0, 0, 0);
        // SAFETY: a valid handle and four writable FILETIMEs.
        let done =
            unsafe { GetProcessTimes(process.0, &mut creation, &mut exit, &mut kernel, &mut user) };
        (done != 0)
            .then(|| (creation / TICKS_PER_SECOND).checked_sub(UNIX_EPOCH_SECONDS))
            .flatten()
    }

    /// When the process `pid` started, as `sysinfo` tells, without reading
    /// every process as it does.
    pub fn start_time(pid: u32) -> Option<u64> {
        started_at(&open_process(pid, PROCESS_QUERY_LIMITED_INFORMATION)?)
    }

    /// A job of the pane, opened by name.
    struct Job {
        name: String,
        handle: Owned,
    }

    impl Job {
        fn open(name: &str) -> Option<Self> {
            let wide = wide(name);
            let access = JOB_OBJECT_QUERY | JOB_OBJECT_ASSIGN_PROCESS;
            // SAFETY: a NUL-terminated name.
            let handle = unsafe { OpenJobObjectW(access, 0, wide.as_ptr()) };
            Some(Self {
                name: name.to_string(),
                handle: Owned::new(handle)?,
            })
        }

        /// Creates the job `name`, held by `holder` (see `hold_in`), or opens
        /// it when it exists: the run that created it holds it, or will; a
        /// new one lets its processes leave it when `breakaway`.
        fn create(name: &str, breakaway: bool, holder: &Owned) -> Result<Self, String> {
            let wide = wide(name);
            // SAFETY: no pointer; then default security, a NUL-terminated
            // name. Cleared first: only an existing job sets the error.
            let handle = unsafe {
                SetLastError(0);
                CreateJobObjectW(std::ptr::null_mut(), wide.as_ptr())
            };
            let existed = last_error() == ERROR_ALREADY_EXISTS;
            let handle = Owned::new(handle)
                .ok_or_else(|| format!("job {name} : erreur {}", last_error()))?;
            if breakaway && !existed {
                let mut info = ExtendedLimitInformation::default();
                info.basic.limit_flags = JOB_OBJECT_LIMIT_BREAKAWAY_OK;
                // SAFETY: a structure of the size given, for its class.
                let done = unsafe {
                    SetInformationJobObject(
                        handle.0,
                        EXTENDED_LIMIT_INFORMATION,
                        (&raw mut info).cast(),
                        size_of::<ExtendedLimitInformation>() as u32,
                    )
                };
                if done == 0 {
                    return Err(format!("job {name} : limites, erreur {}", last_error()));
                }
            }
            let job = Self {
                name: name.to_string(),
                handle,
            };
            // Held once: each copy stays in the holder as long as it runs.
            if !existed {
                job.hold_in(holder)?;
            }
            Ok(job)
        }

        /// Whether the process is in this job.
        fn holds(&self, process: &Owned) -> bool {
            let mut result = 0;
            // SAFETY: two open handles, and an i32 to write to.
            let ok = unsafe { IsProcessInJob(process.0, self.handle.0, &mut result) };
            ok != 0 && result != 0
        }

        /// Puts the process in the job, and in the jobs the job is nested
        /// in; one already there stays. `Err` holds Windows' error code.
        fn assign(&self, process: &Owned) -> Result<(), u32> {
            // SAFETY: two valid handles.
            if unsafe { AssignProcessToJobObject(self.handle.0, process.0) } == 0 {
                return Err(last_error());
            }
            Ok(())
        }

        /// Copies the job's handle into the shell, which keeps the job and
        /// its name as long as it runs. The copy only reads the job, and the
        /// processes the shell starts do not inherit it.
        fn hold_in(&self, shell: &Owned) -> Result<(), String> {
            let mut copy = std::ptr::null_mut();
            // SAFETY: valid handles; the copy lives in the shell, not here.
            let done = unsafe {
                DuplicateHandle(
                    GetCurrentProcess(),
                    self.handle.0,
                    shell.0,
                    &mut copy,
                    JOB_OBJECT_QUERY,
                    0,
                    0,
                )
            };
            if done == 0 {
                return Err(format!(
                    "job {} non confié au shell : erreur {}",
                    self.name,
                    last_error()
                ));
            }
            Ok(())
        }

        fn read(&self) -> Option<JobReading> {
            let mut accounting = BasicAccountingInformation::default();
            // SAFETY: a structure of the size given, for its class.
            let done = unsafe {
                QueryInformationJobObject(
                    self.handle.0,
                    BASIC_ACCOUNTING_INFORMATION,
                    (&raw mut accounting).cast(),
                    size_of::<BasicAccountingInformation>() as u32,
                    std::ptr::null_mut(),
                )
            };
            if done == 0 {
                return None;
            }
            let ticks = accounting.total_user_time + accounting.total_kernel_time;
            Some(JobReading {
                name: self.name.clone(),
                cpu_ms: (ticks / TICKS_PER_MS).max(0) as u64,
                members: self.members(accounting.active_processes as usize)?,
            })
        }

        /// The processes in the job, `expected` of them as last counted.
        fn members(&self, expected: usize) -> Option<Vec<u32>> {
            let mut room = expected + 16;
            // A few tries: processes may join between the count and the list.
            for _ in 0..4 {
                // Two u32 counts, assigned then listed, in the first usize;
                // then one usize per process.
                let mut list = vec![0usize; room + 1];
                // SAFETY: a buffer of the size given.
                let done = unsafe {
                    QueryInformationJobObject(
                        self.handle.0,
                        BASIC_PROCESS_ID_LIST,
                        list.as_mut_ptr().cast(),
                        (list.len() * size_of::<usize>()) as u32,
                        std::ptr::null_mut(),
                    )
                };
                let assigned = list[0] & 0xFFFF_FFFF;
                let listed = list[0] >> 32;
                if done != 0 && listed >= assigned {
                    return Some(list[1..=listed].iter().map(|&pid| pid as u32).collect());
                }
                room = room.max(assigned) * 2;
            }
            None
        }
    }

    /// The jobs of one pane, opened for one run.
    pub struct PaneJobs {
        /// The shell's process, which holds the jobs.
        holder: Owned,
        outer: Job,
        inner: Job,
    }

    impl PaneJobs {
        /// The pane's jobs, if a run gave them to it; `None` too once its
        /// shell ended.
        pub fn open(shell: &Shell) -> Option<Self> {
            // The jobs first: most panes have none (`jobs = false`).
            let outer = Job::open(&outer_name(shell))?;
            let inner = Job::open(&inner_name(shell))?;
            Some(Self {
                holder: open_shell(shell)?,
                outer,
                inner,
            })
        }

        /// The pane's jobs, given now when it has none yet, and the shell in
        /// both (a run may have stopped before). `None` when that fails,
        /// which is logged, when the shell cannot be changed (ended,
        /// elevated), and for a shell that gets none:
        /// - one already in a job (Herdr started by a program that puts its
        ///   processes in one): nested in it, the pane's jobs would change
        ///   what it does to them;
        /// - an MSYS2 or Cygwin one (Git Bash): it starts each program
        ///   outside its job when the job lets it, so that every one would
        ///   spend its first seconds in the outer job only.
        pub fn open_or_create(shell: &Shell) -> Option<Self> {
            if let Some(jobs) = Self::open(shell) {
                // Not in them yet, the shell may have gone into a job of
                // its own since they were made: the outer job, empty, would
                // nest in it.
                if !jobs.outer.holds(&jobs.holder) && in_a_job(&jobs.holder) {
                    return None;
                }
                jobs.shell_in(true);
                return Some(jobs);
            }
            let holder = open_shell(shell)?;
            if in_a_job(&holder) || program(&holder).is_some_and(|exe| is_msys(&exe)) {
                return None;
            }
            Self::create(shell, holder)
                .inspect_err(|e| eprintln!("herdr-sidebar : {e}"))
                .ok()
        }

        fn create(shell: &Shell, holder: Owned) -> Result<Self, String> {
            // Held before the shell joins: a job it is in but that nobody
            // holds could not be found by name again.
            let outer = Job::create(&outer_name(shell), false, &holder)?;
            let inner = Job::create(&inner_name(shell), true, &holder)?;
            // The outer job first: the inner one, empty, then nests in it.
            for job in [&outer, &inner] {
                job.assign(&holder)
                    .map_err(|e| format!("shell {} hors du job : erreur {e}", shell.pid))?;
            }
            Ok(Self {
                holder,
                outer,
                inner,
            })
        }

        /// What the outer job counted, if it could be read and the shell
        /// is in it: once it joins, the job counts all the CPU the shell
        /// used before, which a reading saved earlier would add at once.
        pub fn read(&self) -> Option<JobReading> {
            self.outer.holds(&self.holder).then(|| self.outer.read())?
        }

        /// Puts back in the inner job the processes of the outer one that
        /// left it, as `outer`, this run's reading of it, tells.
        pub fn renest(&self, outer: &JobReading) {
            if !self.shell_in(false) {
                return;
            }
            // The inner job's processes are some of the outer one's.
            let inner: HashSet<u32> = self
                .inner
                .members(outer.members.len())
                .unwrap_or_default()
                .into_iter()
                .collect();
            for &pid in outer.members.iter().filter(|pid| !inner.contains(pid)) {
                // Still in the outer job once opened: not another process
                // that took the pid of one that ended.
                if let Some(process) = open_process(pid, PROCESS_ACCESS)
                    && self.outer.holds(&process)
                {
                    // Refused for a process in a job of its own nested in
                    // the outer one: it stays in the outer one, counted.
                    let _ = self.inner.assign(&process);
                }
            }
        }

        /// Whether the shell is in both jobs; when `join`, it is put in
        /// those it is not in. No other process is put in them before:
        /// empty, a job nests in the job of the first process put in it,
        /// whose limits then apply to the pane's (a Node's job ends its
        /// processes with it).
        fn shell_in(&self, join: bool) -> bool {
            [&self.outer, &self.inner]
                .iter()
                .all(|job| job.holds(&self.holder) || join && job.assign(&self.holder).is_ok())
        }
    }

    /// The pane's shell, if it is still the one started at its start time
    /// (as `sysinfo` tells it, to the second, from the same Windows time),
    /// opened to hold its jobs and to join them; `None` too for a shell this
    /// process may not change (elevated, or another user's).
    fn open_shell(shell: &Shell) -> Option<Owned> {
        let process = open_process(shell.pid, PROCESS_ACCESS | PROCESS_DUP_HANDLE)?;
        (started_at(&process) == Some(shell.start_time)).then_some(process)
    }

    #[cfg(test)]
    mod tests {
        use super::*;
        use std::process::{Command, Stdio};

        /// A process of this test's own, ended on drop.
        struct Child(std::process::Child, u64);

        impl Child {
            fn pid(&self) -> u32 {
                self.0.id()
            }
        }

        impl Drop for Child {
            fn drop(&mut self) {
                let _ = self.0.kill();
                let _ = self.0.wait();
            }
        }

        #[test]
        fn start_times_are_those_sysinfo_reads() {
            use sysinfo::{Pid, ProcessRefreshKind, ProcessesToUpdate, System};
            let child = sleeper();
            let mut system = System::new().unwrap();
            let pid = Pid::from_u32(child.pid());
            system.refresh_processes_specifics(
                ProcessesToUpdate::Some(&[pid]),
                true,
                ProcessRefreshKind::nothing(),
            );
            assert_eq!(system.process(pid).unwrap().start_time(), child.1);
        }

        fn sleeper() -> Child {
            // `ping` waits without a console window of its own nor input.
            let child = Command::new("ping")
                .args(["-n", "30", "127.0.0.1"])
                .stdout(Stdio::null())
                .spawn()
                .unwrap();
            let start = start_time(child.id()).unwrap();
            Child(child, start)
        }

        fn shell_of(process: &Child) -> Shell {
            Shell {
                terminal_id: "test".into(),
                pid: process.pid(),
                start_time: process.1,
            }
        }

        #[test]
        fn jobs_are_found_by_name_and_renest_puts_back_in_the_inner_one() {
            let shell_process = sleeper();
            let shell = shell_of(&shell_process);
            assert!(PaneJobs::open(&shell).is_none());
            // Not `open_or_create`: the tests may run in a job of their own.
            let jobs = PaneJobs::create(&shell, open_shell(&shell).unwrap()).unwrap();
            assert_eq!(jobs.read().unwrap().members, [shell.pid]);
            // A later run opens them by name, as long as the shell runs.
            drop(jobs);
            let jobs = PaneJobs::open(&shell).unwrap();
            assert_eq!(jobs.read().unwrap().members, [shell.pid]);
            assert!(jobs.inner.holds(&jobs.holder));
            // One in the outer job only is put back in the inner one.
            let alone = sleeper();
            let process = open_process(alone.pid(), PROCESS_ACCESS).unwrap();
            jobs.outer.assign(&process).unwrap();
            assert!(!jobs.inner.holds(&process));
            jobs.renest(&jobs.read().unwrap());
            assert!(jobs.inner.holds(&process));
        }

        #[test]
        fn renest_waits_for_the_shell_in_both_jobs() {
            let shell_process = sleeper();
            let shell = shell_of(&shell_process);
            // Jobs a run made but stopped before putting the shell in the
            // inner one.
            let holder = open_shell(&shell).unwrap();
            let outer = Job::create(&outer_name(&shell), false, &holder).unwrap();
            let _inner = Job::create(&inner_name(&shell), true, &holder).unwrap();
            // Not read before the shell is in it.
            assert!(PaneJobs::open(&shell).unwrap().read().is_none());
            outer.assign(&holder).unwrap();
            let other = sleeper();
            let process = open_process(other.pid(), PROCESS_ACCESS).unwrap();
            outer.assign(&process).unwrap();
            let jobs = PaneJobs::open(&shell).unwrap();
            jobs.renest(&jobs.read().unwrap());
            assert!(!jobs.inner.holds(&process));
            // The next `tick` puts the shell in it first, then renests.
            let jobs = PaneJobs::open_or_create(&shell).unwrap();
            assert!(jobs.inner.holds(&holder));
            jobs.renest(&jobs.read().unwrap());
            assert!(jobs.inner.holds(&process));
        }

        #[test]
        fn this_test_s_program_is_read() {
            let me = open_process(std::process::id(), PROCESS_QUERY_LIMITED_INFORMATION).unwrap();
            assert_eq!(program(&me), std::env::current_exe().ok());
        }
    }
}

#[cfg(not(windows))]
mod other {
    use super::JobReading;
    use crate::usage::Shell;

    /// No job objects elsewhere than on Windows: no pane has jobs, and
    /// neither `open` nor `open_or_create` gives one.
    pub enum PaneJobs {}

    pub fn start_time(_pid: u32) -> Option<u64> {
        None
    }

    impl PaneJobs {
        pub fn open(_shell: &Shell) -> Option<Self> {
            None
        }

        pub fn open_or_create(_shell: &Shell) -> Option<Self> {
            None
        }

        pub fn read(&self) -> Option<JobReading> {
            match *self {}
        }

        pub fn renest(&self, _outer: &JobReading) {
            match *self {}
        }
    }
}

/// Real process trees, with the jobs and without.
#[cfg(all(windows, test))]
mod scenarios;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_follow_the_shell() {
        let shell = Shell {
            terminal_id: "t".into(),
            pid: 42,
            start_time: 1700,
        };
        assert_eq!(outer_name(&shell), "Local\\herdr-sidebar-42-1700");
        assert_eq!(inner_name(&shell), "Local\\herdr-sidebar-42-1700-i");
    }

    #[test]
    fn msys_programs_are_told_by_their_runtime() {
        let root = std::env::temp_dir().join(format!("herdr-sidebar-msys-{}", std::process::id()));
        let (bin, usr_bin) = (root.join("bin"), root.join("usr").join("bin"));
        let other = root.join("other").join("bin");
        for dir in [&bin, &usr_bin, &other] {
            std::fs::create_dir_all(dir).unwrap();
        }
        std::fs::write(usr_bin.join("msys-2.0.dll"), b"").unwrap();
        let result = [
            is_msys(&usr_bin.join("bash.exe")),
            // Git for Windows' launcher, which starts `usr\bin\bash.exe`.
            is_msys(&bin.join("bash.exe")),
            is_msys(&other.join("pwsh.exe")),
        ];
        std::fs::remove_dir_all(&root).unwrap();
        assert_eq!(result, [true, true, false]);
    }
}

//! Running legendary as a group of processes that can be stopped as a whole.
//!
//! legendary is packed into one file: the program unpacks itself into a
//! temporary folder, starts the real process and deletes the folder at the
//! end. The real process starts more of them for downloading.

use std::{
    io,
    process::{Child, Command, ExitStatus},
    thread,
    time::{Duration, Instant},
};

const STOP_TIMEOUT: Duration = Duration::from_secs(5);

/// Keeps a console window from flashing up.
pub fn hide_console(command: &mut Command) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command.creation_flags(CREATE_NO_WINDOW);
    }
    #[cfg(not(windows))]
    let _ = command;
}

pub struct ProcessGroup {
    pub child: Child,
    group: platform::Group,
}

impl ProcessGroup {
    pub fn spawn(mut command: Command) -> io::Result<Self> {
        hide_console(&mut command);
        let (child, group) = platform::spawn(command, true)?;
        Ok(Self { child, group })
    }

    /// For games: they stay open when the launcher closes.
    pub fn spawn_independent(mut command: Command) -> io::Result<Self> {
        hide_console(&mut command);
        let (child, group) = platform::spawn(command, false)?;
        Ok(Self { child, group })
    }

    /// Waits for every process of the group, not only for the first one.
    pub fn wait_for_all(mut self) {
        let _ = self.child.wait();
        while !self.group.is_empty() {
            thread::sleep(Duration::from_secs(1));
        }
    }

    pub fn wait(&mut self) -> io::Result<ExitStatus> {
        self.child.wait()
    }

    /// Stops the working processes first, so that the outer one still
    /// deletes its temporary folder. Then stops whatever is left.
    pub fn stop(&mut self) {
        let deadline = Instant::now() + STOP_TIMEOUT;
        while Instant::now() < deadline {
            self.group.interrupt(self.child.id());
            if matches!(self.child.try_wait(), Ok(Some(_))) {
                break;
            }
            thread::sleep(Duration::from_millis(100));
        }
        self.group.kill();
        let _ = self.child.wait();
    }
}

#[cfg(windows)]
mod platform {
    use super::*;
    use std::os::windows::io::AsRawHandle;
    use win32job::{ExtendedLimitInfo, Job};
    use windows_sys::Win32::{
        Foundation::CloseHandle,
        System::Threading::{OpenProcess, TerminateProcess, PROCESS_TERMINATE},
    };

    pub struct Group(Option<Job>);

    pub fn spawn(mut command: Command, kill_on_close: bool) -> io::Result<(Child, Group)> {
        let mut limits = ExtendedLimitInfo::new();
        if kill_on_close {
            // Windows also ends the job if the launcher itself crashes.
            limits.limit_kill_on_job_close();
        }
        let job = Job::create_with_limit_info(&limits).map_err(io::Error::other)?;
        let mut child = command.spawn()?;
        if let Err(error) = job.assign_process(child.as_raw_handle() as isize) {
            let _ = child.kill();
            return Err(io::Error::other(error));
        }
        Ok((child, Group(Some(job))))
    }

    impl Group {
        fn ids(&self) -> Vec<usize> {
            let ids = self.0.as_ref().map(Job::query_process_id_list);
            ids.and_then(|ids| ids.ok()).unwrap_or_default()
        }

        pub fn is_empty(&self) -> bool {
            self.ids().is_empty()
        }

        pub fn interrupt(&self, outer: u32) {
            for id in self.ids() {
                if id as u32 != outer {
                    terminate(id as u32);
                }
            }
        }

        /// Closing the job ends every process in it.
        pub fn kill(&mut self) {
            self.0 = None;
        }
    }

    fn terminate(id: u32) {
        // SAFETY: the handle is checked before use and closed once. The id
        // comes from our own job.
        unsafe {
            let process = OpenProcess(PROCESS_TERMINATE, 0, id);
            if !process.is_null() {
                TerminateProcess(process, 1);
                CloseHandle(process);
            }
        }
    }
}

#[cfg(unix)]
mod platform {
    use super::*;
    use std::os::unix::process::CommandExt;

    pub struct Group(i32);

    pub fn spawn(mut command: Command, _kill_on_close: bool) -> io::Result<(Child, Group)> {
        let child = command.process_group(0).spawn()?;
        let group = Group(child.id() as i32);
        Ok((child, group))
    }

    impl Group {
        pub fn is_empty(&self) -> bool {
            // SAFETY: signal 0 only checks that the group exists.
            unsafe { libc::killpg(self.0, 0) != 0 }
        }

        /// Same as Ctrl+C in a terminal, which legendary handles itself.
        pub fn interrupt(&self, _outer: u32) {
            self.signal(libc::SIGINT);
        }

        pub fn kill(&mut self) {
            self.signal(libc::SIGKILL);
        }

        fn signal(&self, signal: i32) {
            // SAFETY: only sends a signal to the group created in `spawn`.
            unsafe { libc::killpg(self.0, signal) };
        }
    }
}

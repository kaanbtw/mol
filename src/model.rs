/// One Piscine exercise and the checks mol runs against it.
#[derive(Clone, Copy)]
pub struct Exercise {
    pub module: &'static str,
    pub id: &'static str,
    pub name: &'static str,
    /// Turn-in filenames. Anything else in the exercise directory is a warning.
    pub files: &'static [&'static str],
    pub kind: Kind,
    /// Libc functions the subject allows. Anything else on the cheat list fails the exercise.
    pub allow: &'static [&'static str],
    pub timeout_ms: u64,
    pub tests: &'static [Case],
    /// Produced by `make` / the libft script when `kind` needs a build.
    pub artifact: &'static str,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// Compile the student translation units once and link each test main.
    Objects,
    /// Student provides `main`.
    Program,
    /// `make` must produce `artifact` (do-op).
    Make,
    /// Run a shell script that must produce a static library.
    LibScript,
    /// `make` / `clean` / `fclean` / `re` for libft.
    LibMake,
    /// Only a header is submitted.
    Header,
}

#[derive(Clone, Copy)]
pub enum Case {
    Func {
        name: &'static str,
        source: &'static str,
        expected: &'static str,
        args: &'static [&'static str],
    },
    Prog {
        name: &'static str,
        args: &'static [&'static str],
        stdin: &'static [u8],
        fixtures: &'static [(&'static str, &'static [u8])],
        expect: Expect,
    },
}

impl Case {
    pub fn name(self) -> &'static str {
        match self {
            Case::Func { name, .. } | Case::Prog { name, .. } => name,
        }
    }
}

#[derive(Clone, Copy)]
pub enum Expect {
    Text(&'static str),
    /// An error message: stdout is empty and stderr is exactly this text.
    Stderr(&'static str),
    /// stdout is `argv[0]` plus a newline.
    Argv0,
    /// each argument after argv[0], in order, one per line.
    Lines,
    RevLines,
    SortedLines,
    /// stdout must match this system tool given the same args, cwd and stdin.
    System(&'static str),
}

#[derive(Clone, Debug)]
pub struct TestReport {
    pub name: String,
    pub status: Status,
    pub detail: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    Pass,
    Fail,
    Crash,
    Timeout,
    Asan,
    Missing,
}

#[derive(Clone, Debug)]
pub struct ExReport {
    pub id: String,
    pub name: String,
    pub tests: Vec<TestReport>,
    pub warnings: Vec<String>,
    pub forbidden: Vec<String>,
    pub earned: u32,
    pub total: u32,
}

impl ExReport {
    pub fn ratio(&self) -> f64 {
        if self.total == 0 {
            0.0
        } else {
            self.earned as f64 / self.total as f64
        }
    }

    pub fn full_pass(&self) -> bool {
        self.forbidden.is_empty() && self.total > 0 && self.earned == self.total
    }
}

#[derive(Clone, Debug)]
pub struct ModuleReport {
    pub module: String,
    pub exercises: Vec<ExReport>,
    pub elapsed_ms: u128,
    pub stopped_early: bool,
}

impl ModuleReport {
    pub fn percent(&self) -> f64 {
        if self.exercises.is_empty() {
            return 0.0;
        }
        let sum: f64 = self.exercises.iter().map(ExReport::ratio).sum();
        sum / self.exercises.len() as f64 * 100.0
    }

    pub fn warnings(&self) -> Vec<String> {
        self.exercises
            .iter()
            .flat_map(|e| e.warnings.iter().cloned())
            .collect()
    }
}

#[derive(Clone, Debug)]
pub struct GradeOpts {
    pub root: std::path::PathBuf,
    pub modules: Vec<String>,
    pub strict: bool,
    pub lang: crate::lang::Lang,
    pub data_dir: std::path::PathBuf,
    /// Grade only these exercise ids (for example `ex00`). Empty means all.
    pub only: Vec<String>,
    pub jobs: usize,
}

use std::io::{self, Write};
use std::process::ExitCode;

use mol::cli::{self, Cmd};
use mol::exec;
use mol::grade;
use mol::lang;
use mol::model::GradeOpts;
use mol::render;
use mol::update;
use mol::util;

fn main() -> ExitCode {
    exec::install_signal_handler();
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() {
        args.clear();
    }
    let cmd = match cli::parse(&args) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("mol: {e}");
            eprint!("{}", cli::help(lang::Lang::En));
            return ExitCode::from(2);
        }
    };
    match cmd {
        Cmd::Help => {
            print!("{}", cli::help(lang::Lang::En));
            ExitCode::SUCCESS
        }
        Cmd::Version => {
            println!("mol {}", update::current());
            ExitCode::SUCCESS
        }
        Cmd::CacheClear => {
            let dir = util::data_dir();
            match mol::cache::Cache::clear(&dir) {
                Ok(()) => {
                    println!("cleared {}", dir.join("cache").display());
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("mol: {e}");
                    ExitCode::from(1)
                }
            }
        }
        Cmd::Lang(l) => {
            let dir = util::data_dir();
            if let Err(e) = lang::write_config(&dir, l) {
                eprintln!("mol: {e}");
                return ExitCode::from(1);
            }
            match l {
                lang::Lang::En => println!("language set to en"),
                lang::Lang::Fr => println!("langue : fr"),
                lang::Lang::Es => println!("idioma: es"),
            }
            ExitCode::SUCCESS
        }
        Cmd::Update => match update::update() {
            Ok(msg) => {
                println!("{msg}");
                ExitCode::SUCCESS
            }
            Err(e) => {
                eprintln!("mol: {e}");
                ExitCode::SUCCESS
            }
        },
        Cmd::Uninstall => match update::uninstall() {
            Ok(msg) => {
                println!("{msg}");
                ExitCode::SUCCESS
            }
            Err(e) => {
                eprintln!("mol: {e}");
                ExitCode::from(1)
            }
        },
        Cmd::Grade {
            modules,
            exercises,
            path,
            strict,
            lang: lang_flag,
        } => {
            let data = util::data_dir();
            let lang = lang::resolve(lang_flag, &data);
            let jobs = std::thread::available_parallelism()
                .map(|n| n.get())
                .unwrap_or(4);
            let opts = GradeOpts {
                root: path,
                modules,
                strict,
                lang,
                data_dir: data,
                only: exercises,
                jobs,
            };
            match grade(&opts) {
                Ok(reports) => {
                    if exec::interrupted() {
                        exec::park_until_exit();
                    }
                    if !mol::progress::streamed() {
                        let text = render::render_with(lang, &reports, render::Theme::detect());
                        let mut stdout = io::stdout().lock();
                        let _ = stdout.write_all(text.as_bytes());
                    }
                    if reports
                        .iter()
                        .all(|r| (r.percent() - 100.0).abs() < 0.05 && !r.stopped_early)
                    {
                        ExitCode::SUCCESS
                    } else {
                        ExitCode::from(1)
                    }
                }
                Err(e) => {
                    if exec::interrupted() {
                        exec::park_until_exit();
                    }
                    eprintln!("mol: {e}");
                    ExitCode::from(2)
                }
            }
        }
    }
}

use std::env;
use std::path::PathBuf;

use alyx_compiler::compile;
use alyx_core::{executor::MemoryRenderer, ir::Size};
use alyx_host::{HostOptions, build_web, serve_http_with_runtime};
use alyx_runtime::{App, Command as RuntimeCommand, HeadlessRuntime};
use alyx_widgets::{ButtonWidget, ContainerWidget, IntoIr, TextWidget, Widget};

type CliResult<T> = Result<T, Box<dyn std::error::Error>>;

fn main() {
    let args = env::args().skip(1).collect::<Vec<_>>();
    match parse_command(&args) {
        Command::Help => {
            print_help();
        }
        Command::BuildWeb { output_dir } => match run_build_web(output_dir) {
            Ok(path) => println!("wrote static export to {}", path.display()),
            Err(error) => {
                eprintln!("build-web failed: {error}");
                std::process::exit(1);
            }
        },
        Command::Serve { port, output_dir } => {
            let options = HostOptions {
                address: "127.0.0.1".to_string(),
                port,
                output_dir,
            };
            println!("starting preview at {}:{}", options.address, options.port);
            if let Err(error) = run_serve(options) {
                eprintln!("serve failed: {error}");
                std::process::exit(1);
            }
        }
    }
}

enum Command {
    Help,
    BuildWeb { output_dir: PathBuf },
    Serve { port: u16, output_dir: PathBuf },
}

fn parse_command(args: &[String]) -> Command {
    if args.is_empty() {
        return Command::Help;
    }
    match args.first().map(String::as_str) {
        Some("-h") | Some("--help") | Some("help") => Command::Help,
        Some("build-web") => {
            let output_dir = args
                .get(1)
                .map_or_else(|| PathBuf::from("dist"), PathBuf::from);
            Command::BuildWeb { output_dir }
        }
        Some("serve") => {
            let (port, output_dir) = match args.get(1).map(String::as_str) {
                Some(value) => {
                    if let Ok(port) = value.parse::<u16>() {
                        (
                            port,
                            args.get(2)
                                .map_or_else(|| PathBuf::from("dist"), PathBuf::from),
                        )
                    } else {
                        let port = args
                            .get(2)
                            .and_then(|value| value.parse::<u16>().ok())
                            .unwrap_or(3000);
                        (port, PathBuf::from(value))
                    }
                }
                None => (3000, PathBuf::from("dist")),
            };
            Command::Serve { port, output_dir }
        }
        Some(_other) => Command::Help,
        None => Command::Help,
    }
}

fn run_build_web(output_dir: PathBuf) -> CliResult<PathBuf> {
    let ui = cli_demo_ui();
    let output = compile(
        &ui,
        Size {
            width: 320.0,
            height: 120.0,
        },
    );
    let written = build_web(&output.rp, &output_dir)?;
    Ok(written)
}

fn run_serve(options: HostOptions) -> CliResult<()> {
    let mut runtime = HostRuntime::new(
        CliDemoApp,
        Size {
            width: 320.0,
            height: 120.0,
        },
    );
    let mut renderer = MemoryRenderer::default();
    runtime.step(&mut renderer);
    println!(
        "starting runtime-backed preview: {}",
        options.output_dir.join("index.html").display()
    );
    serve_http_with_runtime(&options, &mut runtime, &mut renderer)?;
    Ok(())
}

struct CliDemoApp;

type HostRuntime = HeadlessRuntime<CliDemoApp>;

impl App for CliDemoApp {
    type Message = ();
    type State = ();

    fn initial_state(&self) -> Self::State {}

    fn update(
        &self,
        _state: &mut Self::State,
        _message: Self::Message,
    ) -> Vec<RuntimeCommand<Self::Message>> {
        vec![RuntimeCommand::None]
    }

    fn view(&self, _state: &Self::State) -> alyx_core::ir::IrNode<Self::Message> {
        cli_demo_ui()
    }
}

fn cli_demo_ui() -> alyx_core::ir::IrNode<()> {
    Widget::Container(
        ContainerWidget::column(vec![
            Widget::Text(TextWidget::new("Alyx CLI Demo").size(160.0, 24.0)),
            Widget::Button(ButtonWidget {
                label: TextWidget::new("noop"),
                on_click: Some(()),
            }),
            Widget::Container(
                ContainerWidget::column(vec![Widget::Text(
                    TextWidget::new("static export demo").size(140.0, 18.0),
                )])
                .gap(6.0),
            ),
        ])
        .gap(10.0)
        .with_padding(12.0, 12.0, 12.0, 12.0),
    )
    .into_ir()
}

fn print_help() {
    println!("Alyx CLI");
    println!("Usage: alyx <command> [options]");
    println!("Commands:");
    println!("  help                   Show this help");
    println!("  build-web [dir]        Build static bundle into [dir] (default: dist)");
    println!(
        "  serve [port] [dir]     Start static preview server from [dir] (default: 3000, dist)"
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn help_when_no_args() {
        let command = parse_command(&[]);
        assert!(matches!(command, Command::Help));
    }

    #[test]
    fn parse_build_web_dir() {
        let command = parse_command(&[String::from("build-web"), String::from("tmp")]);
        assert!(matches!(
            command,
            Command::BuildWeb { output_dir } if output_dir == std::path::Path::new("tmp")
        ));
    }

    #[test]
    fn parse_serve_defaults() {
        let command = parse_command(&[String::from("serve")]);
        assert!(matches!(
            command,
            Command::Serve { port, output_dir }
                if port == 3000 && output_dir == std::path::Path::new("dist")
        ));
    }

    #[test]
    fn parse_serve_dir_first() {
        let command = parse_command(&[String::from("serve"), String::from("dist")]);
        assert!(matches!(
            command,
            Command::Serve { port, output_dir }
                if port == 3000 && output_dir == std::path::Path::new("dist")
        ));
    }

    #[test]
    fn parse_serve_custom_host_and_port() {
        let command = parse_command(&[
            String::from("serve"),
            String::from("8080"),
            String::from("static"),
        ]);
        assert!(matches!(
            command,
            Command::Serve { port, output_dir }
                if port == 8080 && output_dir == std::path::Path::new("static")
        ));
    }

    #[test]
    fn help_for_unknown_command() {
        let command = parse_command(&[String::from("unexpected")]);
        assert!(matches!(command, Command::Help));
    }
}

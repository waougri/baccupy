use clap::{CommandFactory, Parser, Subcommand};
use serde::{Deserialize, Serialize};
use ssh2::{Session, Sftp};
use std::{fs, net::TcpStream, path::PathBuf};
use tracing::{Level, debug, info, trace};

#[derive(Default, Parser, Debug)]
#[command(version, about, long_about = None)]
pub struct BaccupyCli {
    #[command(subcommand)]
    command: BaccupyCommand,
}

#[derive(Subcommand, Debug)]
enum BaccupyCommand {
    Run {
        #[arg(short, long, value_name = "FILE")]
        config_path: PathBuf,

        #[arg(short, long, value_name = "DRY")]
        dry: bool,

        #[arg(short, long, value_name = "IS_VERBOSE")]
        verbose: bool,
    },

    List {},
    PrintHelp {},
}

impl Default for BaccupyCommand {
    fn default() -> Self {
        Self::PrintHelp {}
    }
}

#[derive(Default, Serialize, Debug, Deserialize)]
pub struct Auth {
    username: String,
    password: String,
    hostname: String,
    port: Option<i32>,
}

#[derive(Default, Serialize, Debug, Deserialize)]
pub struct Log {
    log_directory: PathBuf,
}

#[derive(Default, Serialize, Debug, Deserialize)]
pub struct BaccupyConfig {
    auth: Auth,
    log: Log,
}

#[derive(Debug)]
pub struct Baccupy {
    pub cli: BaccupyCli,
    pub conf: BaccupyConfig,
    pub port: i32,
    pub log_level: Level,
}

impl Default for Baccupy {
    fn default() -> Self {
        Self {
            cli: BaccupyCli::parse(),
            conf: Default::default(),
            port: Default::default(),
            log_level: Level::INFO,
        }
    }
}

impl Baccupy {
    fn parse_cli_args(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        info!("Parsing CLI args...");

        match &self.cli.command {
            BaccupyCommand::Run {
                config_path,
                dry: _,
                verbose,
            } => {
                let content = fs::read_to_string(config_path).expect("Failed to read file.");
                self.conf = toml::from_str::<BaccupyConfig>(&content)?;
                match &self.conf.auth.port {
                    Some(cport) => {
                        self.port = *cport;
                        trace!("Using user-specified port of port = {}", self.port);
                    }
                    None => {
                        self.port = 22;
                        trace!("No port was specified, using default ssh port. port = 22")
                    }
                }

                if *verbose {
                    self.log_level = Level::TRACE;
                    trace!("Verbose mode is on!")
                } else {
                    trace!("Keeping the logging to a minimum...shhh");
                    self.log_level = Level::INFO
                }
            }
            BaccupyCommand::List {} => todo!(),
            BaccupyCommand::PrintHelp {} => {
                BaccupyCli::command().print_long_help()?;
                std::process::exit(0);
            }
        }
        Ok(())
    }

    fn connect_to_server(
        &self,
        server_address: &String,
    ) -> Result<Sftp, Box<dyn std::error::Error>> {
        let tcp = TcpStream::connect(&server_address)?;
        info!("Attempting connection to {}", &server_address);
        let mut session = Session::new()?;
        session.set_tcp_stream(tcp);
        let _ = session.handshake()?;

        let _ = session.userauth_password(&self.conf.auth.username, &self.conf.auth.password);
        assert!(session.authenticated());

        let sftp = session.sftp()?;

        Ok(sftp)
    }

    pub fn run(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        match &self.parse_cli_args() {
            Ok(_) => {
                debug!("Successfully read cli args.")
            }
            Err(err) => {
                eprintln!("CLI_PARSING_ERROR: {:?}", err)
            }
        }

        info!(
            "Stating baccuppy, with the current config:\n {:#?} !",
            self.conf
        );

        let server_address = format!("{:?}:{:?}", &self.conf.auth.hostname, self.port);
        let _sftp = self.connect_to_server(&server_address);

        Ok(())
    }
}

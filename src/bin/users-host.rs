const SERVICE_NAME: &str = "org.nixos.SystemConfiguration";
const VERSION: &str = env!("CARGO_PKG_VERSION");

use std::env;

use anyhow::Context;
use clap::Parser;
use homed_reconciler::{
    record::UserRecord,
    systemd::{
        self,
        user_database::{self, Call_GetGroupRecord, Call_GetMemberships, Call_GetUserRecord},
    },
};
use varlink::{ListenConfig, VarlinkService};

const RECORD: &str = include_str!("../../record.json");

#[derive(Clone)]
struct UserServer(UserRecord);

impl systemd::VarlinkInterface for UserServer {}

impl user_database::VarlinkInterface for UserServer {
    fn get_user_record(
        &self,
        call: &mut dyn Call_GetUserRecord,
        uid: Option<i64>,
        user_name: Option<String>,
        service: String,
    ) -> Result<(), varlink::Error> {
        if service != SERVICE_NAME {
            return Ok(call.reply_bad_service()?);
        }

        if (uid == Some(1002) || uid.is_none())
            || (user_name == Some("another".to_string()) || user_name.is_none())
        {
            // TODO: censor record protected field if caller not authorized to view it
            let record = serde_json::to_value(&self.0)
                .map_err(|_| varlink::context!(varlink::ErrorKind::Server))?;

            call.reply(record, Some(false))?;
        } else {
            call.reply_no_record_found()?;
        }

        Ok(())
    }

    fn get_group_record(
        &self,
        call: &mut dyn Call_GetGroupRecord,
        gid: Option<i64>,
        group_name: Option<String>,
        service: String,
    ) -> Result<(), varlink::Error> {
        if service != SERVICE_NAME {
            return Ok(call.reply_bad_service()?);
        }

        call.reply_no_record_found()?;
        Ok(())
    }

    fn get_memberships(
        &self,
        call: &mut dyn Call_GetMemberships,
        user_name: Option<String>,
        group_name: Option<String>,
        service: String,
    ) -> Result<(), varlink::Error> {
        if service != SERVICE_NAME {
            return Ok(call.reply_bad_service()?);
        }

        let mut has_replied = false;

        if user_name == Some("another".to_string()) || group_name == Some("users".to_string()) {
            call.reply("another".to_string(), "users".to_string())?;
            has_replied = true;
        }

        if user_name == Some("another".to_string()) || group_name == Some("wheel".to_string()) {
            call.reply("another".to_string(), "wheel".to_string())?;
            has_replied = true;
        }

        if !has_replied {
            call.reply_no_record_found()?;
        }

        Ok(())
    }
}

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    /// Address where the service will listen on incoming connections
    #[arg(short, long)]
    varlink: Option<String>,
}

fn main() -> anyhow::Result<()> {
    let record: UserRecord = serde_json::from_str(RECORD).unwrap();

    let address = Args::parse()
        .varlink
        .unwrap_or("unix:///proc/self/fd/3".to_string());

    let service = UserServer(record);

    let service = VarlinkService::new(
        "andre4ik3",
        "NixOS Declarative Users",
        VERSION,
        "https://github.com/andre4ik3/homed-reconciler",
        vec![
            Box::new(systemd::new(Box::new(service.clone()))),
            Box::new(user_database::new(Box::new(service.clone()))),
        ],
    );

    varlink::listen(service, &address, &ListenConfig::default())
        .context("while running varlink connection")?;

    Ok(())
}

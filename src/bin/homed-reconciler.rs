use anyhow::{Context, bail, ensure};
use std::{
    collections::HashMap,
    env,
    time::{SystemTime, UNIX_EPOCH},
};
use tokio::fs::read_to_string;

use serde::{Deserialize, Serialize};
use zbus::{
    Connection,
    fdo::PeerProxy,
    names::{BusName, WellKnownName},
    zvariant::ObjectPath,
};
use zbus_systemd::home1::ManagerProxy;

use homed_reconciler::record::{UserDisposition, UserRecord};

/// The home service string checked to ensure the user is from systemd-homed.
const HOME_SERVICE: &str = "io.systemd.Home";

/// Retrieves the current machine ID. There's probably a better way to do this.
async fn get_machine_id(connection: &Connection) -> anyhow::Result<String> {
    let proxy = PeerProxy::new(
        connection,
        BusName::WellKnown(WellKnownName::try_from("org.freedesktop.home1").unwrap()),
        ObjectPath::try_from("/org/freedesktop/home1/Manager").unwrap(),
    )
    .await?;

    let machine_id = proxy.get_machine_id().await?;
    Ok(machine_id)
}

/// NixOS user definition, aka all the options under
/// `services.homed.users.<username>`, serialized as JSON.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct UserDefinition {
    user_name: String,
    adopt: bool,
    real_name: Option<String>,
    email_address: Option<String>,
    location: Option<String>,
}

/// Main function that merges the NixOS user definition with the current
/// systemd-homed one.
fn merge_record(record: &mut UserRecord, user: UserDefinition) {
    record.regular.real_name = user.real_name;
    record.regular.email_address = user.email_address;
    record.regular.location = user.location;

    // TODO: other stuff...
}

/// Retrieves NixOS user definition from JSON file specified in the
/// `RECONCILER_RECORD` environment variable.
async fn get_user() -> anyhow::Result<UserDefinition> {
    let user = env::var("RECONCILER_RECORD")
        .context("while reading RECONCILER_RECORD environment variable")?;

    let user = read_to_string(user)
        .await
        .context("while reading file specified by RECONCILER_RECORD")?;

    let user: UserDefinition =
        serde_json::from_str(&user).context("while deserializing user definition")?;

    Ok(user)
}

/// Retrieves systemd-homed user record.
async fn get_record<'a>(
    manager: &ManagerProxy<'a>,
    machine_id: String,
    name: String,
) -> anyhow::Result<UserRecord> {
    let (record, incomplete, _path) = manager
        .get_user_record_by_name(name)
        .await
        .context("while calling GetUserRecordByName on Manager object")?;

    if incomplete {
        bail!("refusing to process incomplete user record");
    }

    let record: UserRecord =
        serde_json::from_str(&record).context("while deserializing user record")?;

    let status = record
        .status
        .as_ref()
        .context("user record is missing status")?;

    let status = status
        .get(&machine_id)
        .context("user record has no status for current machine id")?;

    let service = status
        .service
        .as_ref()
        .context("user record status is missing service")?;

    let signed_locally = status
        .signed_locally
        .as_ref()
        .context("user record status is missing signedLocally")?;

    let disposition = record
        .regular
        .disposition
        .as_ref()
        .context("user record is missing disposition")?;

    ensure!(
        service == HOME_SERVICE,
        "refusing to process user from unknown service '{service}'"
    );

    ensure!(
        *disposition == UserDisposition::Regular,
        "refusing to process user with non-regular disposition '{disposition:?}'"
    );

    ensure!(
        signed_locally,
        "refusing to process user that is not signed locally"
    );

    Ok(record)
}

/// Writes updated record back to systemd-homed. Note that this takes the full
/// record and overwrites it, as in a complete update, not a partial update.
async fn update_record<'a>(manager: &ManagerProxy<'a>, record: UserRecord) -> anyhow::Result<()> {
    let record = serde_json::to_string(&record).context("while serializing user record")?;

    // NOTE: the "1" flag means offline update, i.e. only update the record on
    // the system, not inside the home area (~/.identity), but it will propagate
    // later when the home area is available
    manager
        .update_home_ex(record, HashMap::new(), 1)
        .await
        .context("while calling Update on Home object")?;

    Ok(())
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let user = get_user()
        .await
        .context("while retrieving user definition")?;

    let connection = Connection::system()
        .await
        .context("while conneting to system bus")?;

    let machine_id = get_machine_id(&connection)
        .await
        .context("while getting machine id")?;

    let manager = ManagerProxy::new(&connection)
        .await
        .context("while creating org.freedesktop.home1.Manager proxy")?;

    let mut record = get_record(&manager, machine_id, user.user_name.clone())
        .await
        .context("while getting user record")?;

    // Remove disallowed fields
    record.status = None;
    record.signature = None;
    record.binding = None;

    let record_before = record.clone();

    if !user.adopt {
        ensure!(record.managed, "refusing to process non-managed user");
    } else {
        record.managed = true;
    }

    // TODO: alphabetical order? not required though, but nice to have
    merge_record(&mut record, user);

    if record_before != record {
        println!("Updating record");

        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .context("while calculating current timestamp")?
            .as_micros() as u64; // TODO: serde doesn't support u128, this might overflow

        record.regular.last_change_u_sec = Some(timestamp);

        // TODO: compare authentication tokens, not entire privileged section
        if record_before.privileged != record.privileged {
            record.regular.last_password_change_u_sec = Some(timestamp);
        }

        update_record(&manager, record)
            .await
            .context("while updating user record")?;
    } else {
        println!("Nothing changed, skipping record update");
    }

    Ok(())
}

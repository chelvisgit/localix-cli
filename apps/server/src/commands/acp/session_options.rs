//! v2's `session/options` and the initial config options `session/new` takes, which the
//! `session.options` capability promises together (v2 session-config-options): the options and
//! commands a session would start with, asked before it is opened (or an open one's, when the
//! request names it), and values for them given with `session/new`. Both read the schema's own
//! types (`acp::v2`, L11). An initial value is held to what its option offers before the session
//! opens, so a refused one opens nothing.

use acp::v2::{InitialSessionConfigOption, SessionOptionsRequest};
use serde::Deserialize;
use serde_json::{Value, json};

use super::config::Settings;
use super::rpc::{self, Error};
use super::wire::Version;
use super::{Connection, Served, commands};

/// What `session/new` carries for this, beside its own fields.
#[derive(Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub(super) struct Initial {
    #[serde(default)]
    config_options: Vec<InitialSessionConfigOption>,
}

impl Initial {
    /// The values given, each an option's id and the id of its value: llx's options are all
    /// selects, so a boolean or another type is refused as one no option takes.
    fn values(self) -> rpc::Result<Vec<(String, String)>> {
        (self.config_options.into_iter())
            .map(|option| match option {
                InitialSessionConfigOption::Object(select) => Ok((select.config_id, select.value)),
                InitialSessionConfigOption::Object2(boolean) => Err(Error::params(format!(
                    "the option {} takes a value id, not a boolean",
                    boolean.config_id
                ))),
                InitialSessionConfigOption::Object3(other) => Err(Error::params(format!(
                    "the option {} takes a value id",
                    other.config_id
                ))),
            })
            .collect()
    }
}

impl Connection {
    /// The settings a new session starts with: the person's model choice and mode.
    fn starting(&self) -> rpc::Result<Settings> {
        let saved = crate::choice::saved();
        let choice = crate::choice::resolve(&self.options.models, saved, None);
        let mode = (self.modes).choose(self.options.mode.as_deref(), self.options.yes);
        Ok(Settings::new(
            mode.map_err(Error::internal)?,
            self.modes.clone(),
            choice.map_err(Error::internal)?,
        ))
    }

    /// `session/options`.
    pub(super) fn session_options(&mut self, id: &Value, params: Value) -> Served {
        let request: SessionOptionsRequest = match rpc::params(params) {
            Ok(request) => request,
            Err(error) => return self.reply(id, Err(error)),
        };
        if let Some(Some(session)) = &request.session_id
            && self.lanes.contains_key(session)
        {
            let settled = self.settled(session, Version::V2);
            return self.reply(id, Ok(settled));
        }
        let result = self.starting().map(|settings| {
            json!({"configOptions":settings.options(Version::V2),
                "availableCommands":commands::available(Version::V2)})
        });
        self.reply(id, result)
    }

    /// `session/new`'s initial values, each one its option offers: checked before the session
    /// opens.
    pub(super) fn initial_values(&self, params: &Value) -> rpc::Result<Vec<(String, String)>> {
        let values = rpc::params::<Initial>(params.clone())?.values()?;
        if values.is_empty() {
            return Ok(values);
        }
        let settings = self.starting()?;
        for (option, value) in &values {
            if !settings.offers(option, value) {
                let why = format!("{value:?} is not one of the values the option {option} offers");
                return Err(Error::params(why));
            }
        }
        Ok(values)
    }

    /// The initial values set on the session just opened, as `session/set_config_option` would.
    pub(super) fn set_initial(
        &mut self,
        session: &str,
        values: &[(String, String)],
    ) -> rpc::Result<()> {
        for (option, value) in values {
            self.change(session, option, value)?;
        }
        Ok(())
    }
}

#[cfg(test)]
#[path = "session_options_tests.rs"]
mod tests;

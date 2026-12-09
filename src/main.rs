use std::{str::FromStr, sync::Arc, time::Duration};

use poise::FrameworkOptions;
use seren_ex::{CommandRegistration, FrameworkConfig, PresenceOptions, SetupOptions, StartOptions};
use serenity::{
    gateway::ActivityData, http::Http, model::user::OnlineStatus, prelude::GatewayIntents,
};
use tokio::time::sleep;

mod commands;
mod nkolib;
mod nkosub;

const NKO_STREAM_SCHEDULE: &str = "0 0 0,9 * * * *";

async fn stream_nko(http: Arc<Http>) {
    let schedule = cron::Schedule::from_str(NKO_STREAM_SCHEDULE).unwrap();
    let mut next_tick = schedule.upcoming(chrono::Utc).next().unwrap();

    loop {
        let now = chrono::Utc::now();
        if now >= next_tick {
            let _ = nkosub::stream(&http).await;

            next_tick = schedule
                .after(&chrono::Utc::now().max(next_tick))
                .next()
                .unwrap();
            continue;
        }

        let wait = (next_tick - now)
            .to_std()
            .unwrap_or(Duration::ZERO)
            .min(Duration::from_secs(60));
        sleep(wait).await;
    }
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let intents = GatewayIntents::all();

    seren_ex::start(StartOptions {
        token_key: Some("TOKEN"),
        intents,
        framework: FrameworkConfig {
            options: FrameworkOptions {
                commands: vec![
                    commands::nko(),
                    commands::nko_join(),
                    commands::nko_leave(),
                    commands::nko_status(),
                ],
                ..Default::default()
            },
            setup: SetupOptions {
                presence: Some(PresenceOptions {
                    activity: Some(ActivityData::competing("comp")),
                    status: OnlineStatus::Online,
                }),
                registration: CommandRegistration::Global,
                log_ready: true,
                custom: None,
            }
            .setup(|ctx, ready, _fw| {
                Box::pin(async move {
                    println!("{} is ready", ready.user.name);

                    let http = ctx.http.clone();
                    tokio::spawn(async move {
                        stream_nko(http).await;
                    });

                    Ok(())
                })
            }),
            common_commands: None,
        },
    })
    .await?;

    Ok(())
}

use laravel::{Application, db, testing::MakesConsoleRequests};
use spatie_activitylog::*;

fn application(run_migrations: bool) -> laravel::Result<Application> {
    let directory = tempfile::tempdir()?;
    Ok(Application::configure()
        .for_testing(directory.path())
        .with_env("DB_CONNECTION", "sqlite")
        .with_env(
            "DATABASE_URL",
            format!(
                "sqlite://{}?mode=rwc",
                directory.path().join("app.sqlite").display()
            ),
        )
        .with_providers(|providers| {
            providers.add(service_provider());
        })
        .with_config(move |config, _| {
            config.set(Config {
                run_migrations,
                ..Config::default()
            });
        })
        .with_services(move |services| {
            services.instance(directory);
        })
        .booted(|_| async {
            db::connection("sqlite")?
                .schema()
                .create("activity_log", |table| {
                    table.id();
                    table.string("log_name").nullable().index();
                    table.text("description");
                    table.string("subject_type").nullable();
                    table.string("subject_id").nullable();
                    table.string("event").nullable();
                    table.string("causer_type").nullable();
                    table.string("causer_id").nullable();
                    table.json("attribute_changes").nullable();
                    table.json("properties").nullable();
                    table.timestamps();
                })
                .await?;
            Ok(())
        })
        .create())
}

#[tokio::test]
async fn an_existing_activity_log_table_is_used_when_migrations_are_disabled() -> laravel::Result<()>
{
    let app = application(false)?;
    app.boot().await?;
    app.command("migrate --force --no-interaction")
        .await
        .assert_successful();
    app.scope(async || -> laravel::Result<()> {
        assert_eq!(db::table("migrations").count().await?, 0);
        ActivityLog::default().activity().log("existing").await?;
        assert_eq!(
            Activity::query().first().await?.unwrap().description,
            "existing"
        );
        Ok(())
    })
    .await
}

#[tokio::test]
async fn the_bundled_migration_still_runs_by_default() -> laravel::Result<()> {
    let app = application(true)?;
    app.boot().await?;
    app.command("migrate --force --no-interaction")
        .await
        .assert_failed();
    Ok(())
}

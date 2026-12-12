use async_trait::async_trait;
use loco_rs::{
    app::{AppContext, Hooks, Initializer},
    bgworker::{BackgroundWorker, Queue},
    boot::{create_app, BootResult, StartMode},
    config::Config,
    controller::AppRoutes,
    db::{self, truncate_table},
    environment::Environment,
    task::Tasks,
    Result,
};
use loco_rs::controller::turbo::Broadcaster;
use loco_rs::storage::{self, Storage};
use migration::Migrator;
use std::path::Path;

#[allow(unused_imports)]
use crate::{
    controllers, initializers,
    models::_entities::{mascotas, productos, users},
    tasks, workers::downloader::DownloadWorker,
};

pub struct App;
#[async_trait]
impl Hooks for App {
    fn app_name() -> &'static str {
        env!("CARGO_CRATE_NAME")
    }

    fn app_version() -> String {
        format!(
            "{} ({})",
            env!("CARGO_PKG_VERSION"),
            option_env!("BUILD_SHA")
                .or(option_env!("GITHUB_SHA"))
                .unwrap_or("dev")
        )
    }

    async fn boot(
        mode: StartMode,
        environment: &Environment,
        config: Config,
    ) -> Result<BootResult> {
        create_app::<Self, Migrator>(mode, environment, config).await
    }

    /// Se ejecuta tras crear el `AppContext` y antes de arrancar.
    /// Lección 51: elegir el driver de storage. Lección 55: registrar el Broadcaster.
    async fn after_context(ctx: AppContext) -> Result<AppContext> {
        // `mem` = en memoria (se pierde al reiniciar). En producción usarías
        // `storage::drivers::local::new()` o S3/GCS/Azure con su feature.
        let ctx = ctx
            .into_builder()
            .storage(Storage::single(storage::drivers::mem::new()).into())
            .build();
        ctx.shared_store.insert(Broadcaster::new(64));
        Ok(ctx)
    }

    async fn initializers(_ctx: &AppContext) -> Result<Vec<Box<dyn Initializer>>> {
        Ok(vec![Box::new(
            initializers::view_engine::ViewEngineInitializer,
        )])
    }

    fn routes(_ctx: &AppContext) -> AppRoutes {
        AppRoutes::with_default_routes() // controller routes below
            .add_route(controllers::hola::routes()) // lección 40
            .add_route(controllers::mascotas::routes()) // lección 42 (scaffold)
            .add_route(controllers::productos::routes()) // lecciones 41, 43, 52, 55
            .add_route(controllers::perfil::routes()) // lecciones 44 y 56
            .add_route(controllers::reportes::routes()) // lección 47
            .add_route(controllers::archivos::routes()) // lección 51
            .add_route(controllers::tienda_web::routes()) // lecciones 54 y 55
            .add_route(controllers::tiempo_real::routes()) // lección 59
            .add_route(controllers::openapi::routes()) // lección 60
            .add_route(controllers::auth::routes())
            .add_route(controllers::page::routes())
    }
    async fn connect_workers(ctx: &AppContext, queue: &Queue) -> Result<()> {
        queue
            .register(crate::workers::reporte_stock::Worker::build(ctx))
            .await?;
        queue.register(DownloadWorker::build(ctx)).await?;
        Ok(())
    }

    #[allow(unused_variables)]
    fn register_tasks(tasks: &mut Tasks) {
        tasks.register(tasks::limpiar_mascotas::LimpiarMascotas);
        // tasks-inject (do not remove)
        tasks.register(tasks::user_create::UserCreate);
        tasks.register(tasks::user_delete::UserDelete);
    }
    async fn truncate(ctx: &AppContext) -> Result<()> {
        truncate_table(&ctx.db, users::Entity).await?;
        truncate_table(&ctx.db, productos::Entity).await?;
        truncate_table(&ctx.db, mascotas::Entity).await?;
        Ok(())
    }
    async fn seed(ctx: &AppContext, base: &Path) -> Result<()> {
        db::seed::<users::ActiveModel>(&ctx.db, &base.join("users.yaml").display().to_string())
            .await?;
        // Lección 45: cargar fixtures de productos
        db::seed::<productos::ActiveModel>(&ctx.db, &base.join("productos.yaml").display().to_string())
            .await?;
        Ok(())
    }
}

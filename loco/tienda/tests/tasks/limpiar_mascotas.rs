//! Lección 49 · Probar una task: se ejecuta con `run_task`, igual que desde la CLI.
use loco_rs::{boot::run_task, task, testing::prelude::*};
use sea_orm::{ActiveModelTrait, EntityTrait, PaginatorTrait, Set};
use serial_test::serial;
use tienda::{app::App, models::_entities::mascotas};

async fn crear(ctx: &loco_rs::app::AppContext, nombre: &str, especie: &str) {
    mascotas::ActiveModel { nombre: Set(nombre.into()), especie: Set(especie.into()), edad: Set(1), ..Default::default() }
        .insert(&ctx.db)
        .await
        .unwrap();
}

#[tokio::test]
#[serial]
async fn borra_solo_la_especie_indicada() {
    let boot = boot_test::<App>().await.unwrap();
    let ctx = &boot.app_context;
    crear(ctx, "Nemo", "pez").await;
    crear(ctx, "Michi", "gato").await;

    let vars = |v: Vec<(&str, &str)>| task::Vars::from_cli_args(v.into_iter().map(|(k, v)| (k.into(), v.into())).collect());
    let nombre = Some("limpiar_mascotas".to_string());

    // dry run: no borra nada
    run_task::<App>(ctx, nombre.as_ref(), &vars(vec![("especie", "pez"), ("dry", "si")])).await.unwrap();
    assert_eq!(mascotas::Entity::find().count(&ctx.db).await.unwrap(), 2);

    run_task::<App>(ctx, nombre.as_ref(), &vars(vec![("especie", "pez")])).await.unwrap();
    assert_eq!(mascotas::Entity::find().count(&ctx.db).await.unwrap(), 1);

    // sin el argumento obligatorio → error
    assert!(run_task::<App>(ctx, nombre.as_ref(), &task::Vars::default()).await.is_err());
}

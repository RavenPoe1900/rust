//! Lecciones 47 y 50 · En test.yaml `workers.mode: ForegroundBlocking`, así que
//! `perform_later` ejecuta el trabajo en el momento y podemos comprobar el email.
use loco_rs::{bgworker::BackgroundWorker, testing::prelude::*};
use serial_test::serial;
use tienda::{
    app::App,
    workers::reporte_stock::{Worker, WorkerArgs},
};

#[tokio::test]
#[serial]
async fn envia_email_si_hay_stock_bajo() {
    let boot = boot_test::<App>().await.unwrap();
    seed::<App>(&boot.app_context).await.unwrap(); // fixtures: stocks 12, 2 y 0

    let args = WorkerArgs { umbral: 5, email: "jefe@tienda.com".into() };
    Worker::perform_later(&boot.app_context, args).await.unwrap();

    let entregas = boot.app_context.mailer.as_ref().unwrap().deliveries();
    assert_eq!(entregas.count, 1);
    let correo = &entregas.messages[0];
    // El correo es MIME crudo: el asunto puede ir codificado (=?utf-8?...) y
    // los acentos en quoted-printable, así que comprobamos fragmentos ASCII.
    assert!(correo.contains("Subject: Stock bajo en 2"));
    assert!(correo.contains("Mouse inal")); // stock 2 < 5
    assert!(correo.contains("Monitor 27")); // stock 0 < 5
    assert!(!correo.contains("Teclado")); // stock 12: no aparece
}

#[tokio::test]
#[serial]
async fn no_envia_nada_si_todo_esta_bien() {
    let boot = boot_test::<App>().await.unwrap();
    seed::<App>(&boot.app_context).await.unwrap();
    Worker::perform_later(&boot.app_context, WorkerArgs { umbral: 0, email: "x@x.com".into() }).await.unwrap();
    assert_eq!(boot.app_context.mailer.as_ref().unwrap().deliveries().count, 0);
}

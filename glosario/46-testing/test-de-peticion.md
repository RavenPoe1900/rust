# Test de petición

> Lección [46 · Testing en Loco](../../loco/lecciones/46-testing.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

Un **test de petición** (*request test*) arranca la aplicación completa, le envía una petición HTTP y comprueba la respuesta (código, cuerpo, cabeceras): lo mismo que harías a mano con `curl`, pero automático. En Loco se escribe con `request::<App, _, _>(|request, ctx| async move { ... })` y usa la configuración y la base de datos de test.

## Ejemplos

```rust
#[tokio::test]
#[serial]
async fn lista_productos() {
    request::<App, _, _>(|request, _ctx| async move {
        let res = request.get("/api/productos").await;
        assert_eq!(res.status_code(), 200);
    })
    .await;
}
```

## Para profundizar

Un test de petición (*request test*) arranca la aplicación completa en memoria (router, middlewares, base de datos de test) y le envía peticiones HTTP reales mediante un cliente de prueba, sin abrir un puerto de red. Verifica el comportamiento de extremo a extremo de un endpoint.

- **En Loco**: `request::<App, _, _>(|request, ctx| async move { ... })` proporciona un `TestServer` (de `axum-test`) y el `AppContext` para preparar datos o comprobar efectos en la base de datos.
- **Aislamiento**: los tests comparten la base de datos, así que se ejecutan con `#[serial]` (crate `serial_test`) y parten de un estado conocido (`seed`, `truncate`).
- **Qué verificar**: código de estado, cuerpo (a menudo con *snapshots*), cabeceras y efectos secundarios (filas creadas, jobs encolados).
- **Coste**: son más lentos que los unitarios; conviene reservarlos para el contrato HTTP y dejar la lógica de dominio a los tests unitarios del modelo.

# 45 · Seeds y fixtures

> Código de la lección: [tienda/src/fixtures/productos.yaml](../tienda/src/fixtures/productos.yaml) · [tienda/src/fixtures/users.yaml](../tienda/src/fixtures/users.yaml) · `Hooks::seed` y `Hooks::truncate` en [tienda/src/app.rs](../tienda/src/app.rs)
> Probar: `cargo loco db seed --reset -e test` (sobre la base de datos de test, para no tocar la tuya)

<!-- nav -->
[← 44 · Autenticación con JWT](44-auth-jwt.md) · [Índice](../../README.md#hoja-de-ruta) · [46 · Testing en Loco →](46-testing.md)
<!-- /nav -->

## Qué vas a aprender

- qué son los **datos de ejemplo** y para qué sirven;
- qué es un **fixture** (un archivo YAML con filas) y qué es un **seed** (cargarlo en la base de datos);
- cómo se escribe un fixture en **YAML**;
- cómo se registra en `Hooks::seed` y se carga con **`cargo loco db seed`**;
- `--reset`, `--dump` y `--from`;
- cómo usar los mismos datos en los **tests**.

Usa lo visto en las lecciones [34](../../samples/34-json/README.md) (serde) y [41](41-modelos-migraciones.md) (modelos, `ActiveModel`).

---

## Conceptos desde cero

### 1. ¿Para qué datos de ejemplo?

Una base de datos recién creada está **vacía**. Para probar la API, enseñarla o ejecutar tests, necesitas datos: algunos productos, un par de usuarios. Insertarlos a mano con `curl` cada vez es lento y cada persona acabaría con datos distintos.

La solución es tener los datos **escritos en archivos** dentro del proyecto y un comando que los carga:

- un **fixture** es el **archivo** con los datos (en Loco, un YAML por tabla en `src/fixtures/`);
- un **seed** (sembrar) es la **acción** de cargarlos en la base de datos.

**Analogía:** un tablero de ajedrez. El fixture es el diagrama de la posición inicial; el seed es colocar las piezas según el diagrama. Siempre empiezas desde la misma posición.

Las migraciones (lección 41) crean la **estructura** (las tablas); los seeds rellenan los **datos**.

### 2. YAML en 1 minuto

**YAML** es un formato de texto para datos, como JSON pero pensado para escribirlo a mano: sin llaves ni comillas obligatorias, y la **sangría** (los espacios a la izquierda) indica qué va dentro de qué.

```yaml
# un comentario
- id: 1                       # el guion empieza un elemento de la lista
  nombre: Teclado mecánico    # clave: valor (2 espacios de sangría)
  precio: 5000
- id: 2                       # otro elemento
  nombre: Mouse inalámbrico
  precio: 2000
```

Es lo mismo que este JSON:

```json
[
  {"id": 1, "nombre": "Teclado mecánico", "precio": 5000},
  {"id": 2, "nombre": "Mouse inalámbrico", "precio": 2000}
]
```

Reglas que dan problemas:
- La sangría es con **espacios**, nunca tabuladores, y todos los campos de un elemento van a la misma altura.
- Los textos no necesitan comillas, salvo que empiecen por caracteres especiales (`$`, `{`, `*`...) o puedan confundirse con otro tipo (`"2026-01-01T00:00:00Z"`, `"true"`). Ante la duda, comillas.
- `---` al principio marca el comienzo del documento; es opcional.

### 3. Un fixture: una lista de filas

[`src/fixtures/productos.yaml`](../tienda/src/fixtures/productos.yaml):

```yaml
---
- id: 1
  nombre: Teclado mecánico
  precio: 5000
  stock: 12
  created_at: "2026-01-01T00:00:00Z"
  updated_at: "2026-01-01T00:00:00Z"
- id: 2
  nombre: Mouse inalámbrico
  precio: 2000
  stock: 2
  created_at: "2026-01-01T00:00:00Z"
  updated_at: "2026-01-01T00:00:00Z"
- id: 3
  nombre: Monitor 27"
  precio: 30000
  stock: 0
  created_at: "2026-01-01T00:00:00Z"
  updated_at: "2026-01-01T00:00:00Z"
```

- Cada elemento es **una fila**, y cada clave **una columna**, con el mismo nombre que en el `Model`.
- **Hay que poner todas las columnas**, incluidas `id`, `created_at` y `updated_at` (en el seed no se rellenan solas, sección 6).
- Poner el `id` a mano hace que los datos sean **siempre iguales**: el producto 1 es siempre el teclado, y los tests pueden contar con ello.

El de usuarios, [`users.yaml`](../tienda/src/fixtures/users.yaml), guarda la contraseña **ya como hash** (lección 44), nunca en claro:

```yaml
- id: 1
  pid: 11111111-1111-1111-1111-111111111111
  email: user1@example.com
  password: "$argon2id$v=19$m=19456,t=2,p=1$ETQBx4rTgNAZhSaeYZKOZg$eYTdH26CRT6nUJtacLDEboP0li6xUwUF/q5nSlQ8uuc"
  api_key: lo-95ec80d7-cb60-4b70-9b4b-9ef74cb88758
  name: user1
  created_at: "2023-11-12T12:34:56.789Z"
  updated_at: "2023-11-12T12:34:56.789Z"
```

### 4. Registrar el fixture: `Hooks::seed`

Loco no carga los YAML por su cuenta: en [`app.rs`](../tienda/src/app.rs) le dices **qué archivo va a qué tabla**:

```rust
async fn seed(ctx: &AppContext, base: &Path) -> Result<()> {
    db::seed::<users::ActiveModel>(&ctx.db, &base.join("users.yaml").display().to_string())
        .await?;
    db::seed::<productos::ActiveModel>(&ctx.db, &base.join("productos.yaml").display().to_string())
        .await?;
    Ok(())
}
```

- `base` es la carpeta de los fixtures (`src/fixtures` por defecto).
- **`db::seed::<productos::ActiveModel>`**: el tipo entre `<...>` indica **en qué tabla** se insertan las filas. Lee el YAML, convierte cada elemento en un `productos::ActiveModel` y lo inserta.
- El **orden importa** si unas tablas apuntan a otras: primero los usuarios y después lo que pertenece a un usuario.

Y `truncate` dice **qué tablas vaciar** antes de volver a sembrar:

```rust
async fn truncate(ctx: &AppContext) -> Result<()> {
    truncate_table(&ctx.db, users::Entity).await?;
    truncate_table(&ctx.db, productos::Entity).await?;
    truncate_table(&ctx.db, mascotas::Entity).await?;
    Ok(())
}
```

### 5. Los comandos

| Comando | Qué hace |
|---|---|
| `cargo loco db seed` | carga los fixtures **sin borrar** lo que ya hay |
| `cargo loco db seed --reset` | **vacía** las tablas de `truncate` y después carga los fixtures |
| `cargo loco db seed --dump` | lo contrario: **exporta** las tablas actuales a archivos YAML |
| `--dump-tables productos` | con `--dump`, solo esas tablas |
| `--from carpeta` | usa otra carpeta de fixtures (o, con `--dump`, guarda ahí) |
| `-e test` | sobre la base de datos de otro entorno (aquí, la de test) |

**`--reset` borra los datos de esas tablas.** En tu base de datos de desarrollo perderías lo que hayas creado a mano. Para practicar, usa `-e test`.

```text
$ cargo loco db seed --reset -e test
$ sqlite3 tienda_test.sqlite "select id, nombre, precio, stock from productos"
1|Teclado mecánico|5000|12
2|Mouse inalámbrico|2000|2
3|Monitor 27"|30000|0
```

**Sembrar dos veces sin `--reset`** falla, porque los `id` ya existen y son clave primaria:

```text
$ cargo loco db seed -e test
Error: DB(Query(SqlxError(Database(SqliteError { code: 1555, message: "UNIQUE constraint failed: users.id" }))))
```

**`--dump`** es útil para crear fixtures a partir de datos reales:

```text
$ cargo loco db seed --dump --dump-tables productos --from /tmp/dump -e test
$ head -6 /tmp/dump/productos.yaml
- created_at: 2026-01-01T00:00:00+00:00
  id: 1
  nombre: Teclado mecánico
  precio: 5000
  stock: 12
  updated_at: 2026-01-01T00:00:00+00:00
```

### 6. Cuando el YAML está mal

Como cada fila se convierte con serde en un `ActiveModel`, los errores son los de la lección 34. Los mensajes reales (sin la larga traza que les sigue):

```yaml
- id: 1
  nombre: Teclado
  precio: caro          # ← texto donde va un número
  stock: 12
```

```text
Error: ... JSON(Error("invalid type: string \"caro\", expected i64", line: 0, column: 0)) ...
```

```yaml
- nombre: Teclado       # ← sin id ni fechas
  precio: 5000
  stock: 12
```

```text
Error: ... JSON(Error("missing field `created_at`", line: 0, column: 0)) ...
```

El mismo `missing field` aparece si escribes mal una columna (`stok: 12`): la clave desconocida se ignora y falta la buena.

En el mensaje pone `JSON` aunque el archivo sea YAML: Loco convierte el YAML a un valor JSON y luego lo pasa a serde. Por eso `line: 0, column: 0` no ayuda a localizar el error; busca el campo que nombra.

### 7. Los mismos datos en los tests

El punto fuerte de los fixtures: cada test puede empezar **desde los mismos datos**. En [`tests/requests/lecciones.rs`](../tienda/tests/requests/lecciones.rs):

```rust
#[tokio::test]
#[serial]
async fn l27_l34_seed_y_cache() {
    request::<App, _, _>(|request, ctx| async move {
        seed::<App>(&ctx).await.unwrap();                      // carga los fixtures
        let lista: Vec<ProductoDto> = request.get("/api/productos").await.json();
        assert_eq!(lista.len(), 3);                            // sabemos que hay 3
        // ...
    })
    .await;
}
```

`seed::<App>(&ctx)` llama a tu `Hooks::seed`. Como el fixture tiene exactamente 3 productos, el test puede afirmar `len() == 3`. Sin fixtures, el resultado dependería de lo que hubiese en la base de datos ese día. Los tests de Loco se ven en la lección 46.

---

## Qué hay en el código

| Nivel | Qué hacer | Qué verás |
|---|---|---|
| 🟢 Básico | Leer [productos.yaml](../tienda/src/fixtures/productos.yaml) y añadir un producto (con `id: 4` y las fechas) | El formato YAML de un fixture (secciones 2 y 3) |
| 🟡 Intermedio | Leer `seed` y `truncate` en [app.rs](../tienda/src/app.rs); lanzar `cargo loco db seed --reset -e test` | Cómo se registra y se carga (secciones 4 y 5) |
| 🔴 Avanzado | Leer `l27_l34_seed_y_cache` en [tests/requests/lecciones.rs](../tienda/tests/requests/lecciones.rs) y ejecutar `cargo test l27` | Fixtures en los tests (sección 7) |

**Del código, lo que no se ha explicado arriba:**
- `#[serial]` en el test hace que no se ejecute a la vez que otros tests marcados igual: todos comparten la misma base de datos de test y se pisarían (lección 46).
- La base de datos de **desarrollo** de este proyecto tiene un cuarto producto, Webcam, que no está en el fixture: se añadió después con un `POST` a `/api/productos`. Si haces `seed --reset` sin `-e test`, desaparecerá.

## Si vienes de NestJS

| NestJS / TypeORM | Loco |
|---|---|
| `typeorm-seeding`, `typeorm-extension` o un script `seed.ts` | `Hooks::seed` + `cargo loco db seed`, incluido |
| factories con `faker` | fixtures YAML fijos (para datos aleatorios, código en `seed`) |
| `prisma db seed` | `cargo loco db seed` |
| `prisma migrate reset` (borra y siembra) | `cargo loco db seed --reset` (solo vacía y siembra; `db reset` rehace las tablas) |

## Errores comunes

| Error / problema | Causa | Solución |
|---|---|---|
| `UNIQUE constraint failed: users.id` | Se sembró dos veces sin vaciar | `cargo loco db seed --reset` |
| `missing field created_at` | Faltan columnas en el YAML (o una está mal escrita) | Poner todas las columnas con su nombre exacto |
| `invalid type: string "caro", expected i64` | Un valor del tipo equivocado | Corregir el valor |
| Error de YAML al leer el archivo | Sangría con tabuladores o desalineada | Solo espacios, campos a la misma altura |
| Un fixture nuevo no se carga | No se añadió el `db::seed::<...>` en `Hooks::seed` | Registrarlo |
| Datos de desarrollo perdidos | Se usó `--reset` sin `-e test` | Usar `-e test` para practicar |
| `FOREIGN KEY constraint failed` | Se siembra una tabla antes de la tabla a la que apunta | Cambiar el orden en `seed` |

## Cómo funciona por dentro

**`db::seed` es genérico.** `db::seed::<A>(db, ruta)` funciona para cualquier `ActiveModel` que se pueda deserializar: lee el YAML, lo convierte en una lista de valores y, para cada uno, lo deserializa en `A` (serde, lección 34) y llama a `insert`. Por eso los nombres de las claves tienen que coincidir con los campos del modelo.

**El `id` puesto a mano y el contador.** La base de datos lleva un contador para numerar las filas nuevas. Insertar filas con `id` explícito no lo avanza, y el siguiente `INSERT` normal podría intentar usar el `id` 1 y fallar. Por eso, después de cada fixture, `db::seed` pone el contador en el `id` más alto de la tabla (`setval` en PostgreSQL, `sqlite_sequence` en SQLite).

**`truncate` frente a `db reset`.** `seed --reset` solo **vacía** las tablas que listas en `truncate`; la estructura queda igual. `cargo loco db reset` **borra y vuelve a crear** todas las tablas desde las migraciones.

## Resumen

- Un **fixture** es un archivo con datos de ejemplo (YAML en `src/fixtures/`); un **seed** es cargarlo en la base de datos.
- Cada elemento del YAML es una fila, con **todas** sus columnas (`id`, `created_at`, `updated_at` incluidas). Las contraseñas, como hash.
- Se registra en **`Hooks::seed`** con `db::seed::<tabla::ActiveModel>(...)`; **`Hooks::truncate`** dice qué tablas vaciar.
- `cargo loco db seed` carga, **`--reset`** vacía y carga, **`--dump`** exporta. Practica con **`-e test`**.
- En los tests, `seed::<App>(&ctx)` garantiza que todos empiezan desde los mismos datos.

## Glosario de esta lección

Cada término tiene su ficha con explicación y ejemplos:

[Seed](../../glosario/45-seeds-fixtures/seed.md) · [Fixture](../../glosario/45-seeds-fixtures/fixture.md)

Índice completo: [GLOSARIO.md](../../GLOSARIO.md)

---

<!-- nav -->
[← 44 · Autenticación con JWT](44-auth-jwt.md) · [Índice](../../README.md#hoja-de-ruta) · [46 · Testing en Loco →](46-testing.md)
<!-- /nav -->

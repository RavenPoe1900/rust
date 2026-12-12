# 41 · Modelos y migraciones con SeaORM

> Código de la lección: [tienda/migration/src/](../tienda/migration/src/) · [tienda/src/models/productos.rs](../tienda/src/models/productos.rs) · [tienda/src/models/_entities/productos.rs](../tienda/src/models/_entities/productos.rs) · [tienda/src/controllers/productos.rs](../tienda/src/controllers/productos.rs)
> Probar (con el servidor arrancado): `curl localhost:5150/api/productos`

<!-- nav -->
[← 40 · Primer proyecto con Loco](40-primer-proyecto.md) · [Índice](../../README.md#hoja-de-ruta) · [42 · CRUD con scaffold →](42-scaffold-crud.md)
<!-- /nav -->

## Qué vas a aprender

- qué es un **ORM** y qué es **SeaORM**;
- qué es un **modelo** y una **entidad**;
- qué es una **migración** y cómo se aplica (`cargo loco db migrate`);
- cómo generar un modelo con `cargo loco generate model`;
- las piezas que genera SeaORM: **`Entity`**, **`Model`**, **`ActiveModel`** y **`Column`**;
- cómo **consultar**, **crear**, **actualizar** y **borrar** filas sin escribir SQL;
- dónde va **tu** lógica (`src/models/productos.rs`) y qué no se toca (`_entities/`);
- por qué no se devuelve el modelo tal cual en la API (**DTO**).

Conviene haber leído las lecciones [39](../../samples/39-db-sqlx/README.md) (bases de datos, SQL, tablas, transacciones) y [40](40-primer-proyecto.md) (estructura de Loco y `AppContext`).

---

## Conceptos desde cero

### 1. Del SQL a mano a un ORM

En la lección 39 escribías el SQL a mano y sqlx lo ejecutaba:

```rust
let p: Option<Producto> = sqlx::query_as("SELECT * FROM productos WHERE id = ?")
    .bind(1)
    .fetch_optional(&pool)
    .await?;
```

Funciona, pero tiene inconvenientes: el SQL es texto, así que **un error en el nombre de una columna solo se descubre al ejecutar**; y para cada tabla escribes una y otra vez los mismos `SELECT`, `INSERT` y `UPDATE`.

Un **ORM** (*Object-Relational Mapping*) es una librería que **traduce entre tablas y structs**: describes la tabla una vez con un struct y el ORM **genera el SQL** por ti. La misma consulta con un ORM:

```rust
let p = Entity::find_by_id(1).one(&ctx.db).await?;
```

**SeaORM** es el ORM que usa Loco. Está construido sobre sqlx: por debajo sigue enviando SQL, pero tú escribes Rust.

### 2. Modelo y entidad

Un **modelo** es la representación en tu código de **un tipo de dato de la aplicación**, guardado en una tabla: un producto, un usuario, un pedido. Incluye su estructura (qué campos tiene) y su lógica (cómo se valida, qué cálculos hace...).

En SeaORM, la parte que describe la tabla se llama **entidad** (*entity*). Para la tabla `productos` hay tres tipos relacionados:

| Tipo | Qué representa | Para qué |
|---|---|---|
| **`Entity`** | la **tabla** entera | empezar consultas: `Entity::find()`, `Entity::delete_by_id(1)` |
| **`Model`** | **una fila leída** | lo que te devuelven las consultas; un struct normal |
| **`ActiveModel`** | **una fila para escribir** | insertar o actualizar |

Y un cuarto, **`Column`**: un enum con una variante por columna (`Column::Nombre`, `Column::Stock`...), para usar en filtros y ordenaciones.

**Analogía:** un archivador de fichas. `Entity` es el archivador; cada `Model` es una ficha que has sacado para leerla; un `ActiveModel` es una ficha que estás rellenando o corrigiendo antes de guardarla.

### 3. Migraciones: la estructura de la base de datos en el código

Antes de guardar productos, la tabla `productos` tiene que existir. En la lección 39 la creabas con `CREATE TABLE` dentro del programa. En un proyecto real eso no basta: la estructura **cambia con el tiempo** (hoy añades una columna, mañana otra tabla), y todas las copias de la base de datos (la tuya, la de tus compañeros, la de producción) tienen que hacer los mismos cambios en el mismo orden.

Una **migración** es un **archivo con un cambio de la estructura** de la base de datos. Cada una tiene una fecha en el nombre y se aplican en orden:

```text
migration/src/
├── lib.rs                              ← la lista de migraciones, en orden
├── m20220101_000001_users.rs           ← crea la tabla users
├── m20261211_072943_productos.rs       ← crea la tabla productos
└── m20261211_073438_mascotas.rs        ← crea la tabla mascotas
```

**Analogía:** el historial de cambios de un documento compartido. Cada migración es un cambio; cualquiera puede partir de cero y aplicarlos todos para llegar al mismo estado. La base de datos guarda en una tabla especial qué migraciones ya aplicó, para no repetirlas.

En Loco, las migraciones son **código Rust**. Esta es la de productos:

```rust
impl MigrationTrait for Migration {
    async fn up(&self, m: &SchemaManager) -> Result<(), DbErr> {
        create_table(
            m,
            "productos",
            &[
                ("id", ColType::PkAuto),
                ("nombre", ColType::String),
                ("precio", ColType::BigInteger),
                ("stock", ColType::BigInteger),
            ],
            &[],
        )
        .await
    }

    async fn down(&self, m: &SchemaManager) -> Result<(), DbErr> {
        drop_table(m, "productos").await
    }
}
```

- **`up`**: aplica el cambio (crear la tabla con sus columnas).
- **`down`**: lo deshace (borrar la tabla). Sirve para volver atrás si te equivocas.
- `ColType::PkAuto` es una clave primaria que se numera sola; `ColType::String` es texto obligatorio; `ColType::BigInteger`, un número entero grande.

SeaORM convierte eso en este SQL (en SQLite):

```sql
CREATE TABLE "productos" (
  "created_at" timestamp_with_timezone_text NOT NULL DEFAULT CURRENT_TIMESTAMP,
  "updated_at" timestamp_with_timezone_text NOT NULL DEFAULT CURRENT_TIMESTAMP,
  "id" integer NOT NULL PRIMARY KEY AUTOINCREMENT,
  "nombre" varchar NOT NULL,
  "precio" integer NOT NULL,
  "stock" integer NOT NULL
);
```

Fíjate en `created_at` y `updated_at`: Loco añade a cada tabla **la fecha de creación y de última modificación**, y las rellena solo.

**Comandos de migraciones:**

| Comando | Qué hace |
|---|---|
| `cargo loco db migrate` | aplica las migraciones pendientes |
| `cargo loco db status` | muestra cuáles están aplicadas |
| `cargo loco db down` | deshace la última |
| `cargo loco db reset` | borra todas las tablas y vuelve a aplicar todo (¡se pierden los datos!) |
| `cargo loco db entities` | regenera los archivos de `src/models/_entities/` leyendo la base de datos |

```text
$ cargo loco db status
Migration 'm20220101_000001_users'... Applied
Migration 'm20261211_072943_productos'... Applied
Migration 'm20261211_073438_mascotas'... Applied
```

En desarrollo no hace falta lanzar `migrate` a mano: con `auto_migrate: true` en la configuración, `cargo loco start` aplica las pendientes al arrancar (`database: automigrate` en el mensaje de arranque).

### 4. Generar un modelo

No hace falta escribir la migración ni la entidad a mano. El generador lo hace todo:

```bash
cargo loco generate model producto nombre:string! precio:int! stock:int!
```

- `producto`: el nombre del modelo, en singular. La tabla se llamará en **plural** (`productos`).
- `nombre:string!`: una columna `nombre` de tipo texto. El **`!`** significa obligatoria (`NOT NULL`); sin él, la columna admite valores vacíos y en Rust será `Option<...>`.
- Otros tipos: `int`, `big_int`, `float`, `bool`, `text`, `date`, `date_time` (fecha y hora), `tstz` (fecha y hora con zona horaria), `uuid`, `json`... y `references` para enlazar con otra tabla (`user:references`).

Crea:
1. la **migración** en `migration/src/` y la registra en `migration/src/lib.rs`;
2. la **entidad** en `src/models/_entities/productos.rs`;
3. el archivo **tuyo** `src/models/productos.rs`;
4. un **test** del modelo en `tests/models/`.

Después, `cargo loco db migrate` (o arrancar el servidor) crea la tabla.

**Cuidado con el plural.** Loco pone los nombres en plural **en inglés**: `producto` → `productos` funciona, pero `gato` se convirtió en `gatoes`. Elige nombres que pluralicen bien añadiendo una `s`, o corrige los nombres a mano.

### 5. Lo generado y lo tuyo

Esta es la entidad generada, [`_entities/productos.rs`](../tienda/src/models/_entities/productos.rs):

```rust
//! `SeaORM` Entity, @generated by sea-orm-codegen 2.0

#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "productos")]
pub struct Model {
    pub created_at: DateTimeWithTimeZone,
    pub updated_at: DateTimeWithTimeZone,
    #[sea_orm(primary_key)]
    pub id: i64,
    pub nombre: String,
    pub precio: i64,
    pub stock: i64,
}
```

- Un struct `Model` con un campo por columna.
- `#[sea_orm(table_name = "productos")]` dice a qué tabla corresponde.
- **`DeriveEntityModel`** es un derive (como `Serialize`, lección 34) que, a partir del struct, genera `Entity`, `Column` y `ActiveModel`.

**No se toca.** La carpeta `_entities/` se **regenera** con `cargo loco db entities` cada vez que cambia la base de datos: lo que escribas ahí se perdería.

**Tu lógica va en [`src/models/productos.rs`](../tienda/src/models/productos.rs)**, que nunca se regenera:

```rust
pub use super::_entities::productos::{ActiveModel, Entity, Model};

// lógica para leer: métodos sobre una fila
impl Model {}

// lógica para escribir
impl ActiveModel {}

// consultas propias: buscadores
impl Entity {}
```

Por ejemplo, podrías añadir `impl Model { pub fn agotado(&self) -> bool { self.stock == 0 } }` o un buscador `impl Entity { pub async fn con_stock_bajo(...) }`.

Ese archivo también tiene **`before_save`**, un hook que se ejecuta **antes de guardar** cualquier producto. El generado actualiza `updated_at` en cada modificación; podrías añadir ahí normalizaciones (quitar espacios del nombre, por ejemplo).

### 6. Leer: `find`

Las consultas empiezan en `Entity` y terminan con un método que las **ejecuta**. Son async, así que llevan `.await`, y devuelven `Result`, así que llevan `?`:

```rust
use crate::models::_entities::productos::{ActiveModel, Column, Entity};

// todas las filas → Vec<Model>
let todos = Entity::find().all(&ctx.db).await?;
println!("hay {} productos", todos.len());

// una por clave primaria → Option<Model>
let uno = Entity::find_by_id(1).one(&ctx.db).await?;
println!("{:?}", uno.map(|p| p.nombre));

let ninguno = Entity::find_by_id(999).one(&ctx.db).await?;
println!("{:?}", ninguno);
```

```text
hay 4 productos
Some("Teclado mecánico")
None
```

**Filtrar y ordenar** con las columnas de `Column`:

```rust
let pocos = Entity::find()
    .filter(Column::Stock.lt(5))          // WHERE stock < 5
    .order_by_asc(Column::Precio)         // ORDER BY precio
    .all(&ctx.db)
    .await?;

for p in &pocos {
    println!("{} → stock {}, precio {}", p.nombre, p.stock, p.precio);
}
```

```text
Webcam → stock 4, precio 800
Mouse inalámbrico → stock 2, precio 2000
Monitor 27" → stock 0, precio 30000
```

| Condición | SQL |
|---|---|
| `Column::Stock.eq(0)` | `stock = 0` |
| `Column::Stock.lt(5)` / `.gt(5)` | `stock < 5` / `stock > 5` |
| `Column::Stock.lte(5)` / `.gte(5)` | `<=` / `>=` |
| `Column::Nombre.contains("Mouse")` | `nombre LIKE '%Mouse%'` |
| `Column::Id.is_in([1, 2, 3])` | `id IN (1, 2, 3)` |

**Contar** sin traer las filas:

```rust
let n = Entity::find().filter(Column::Nombre.contains("Mouse")).count(&ctx.db).await?;
println!("con 'Mouse': {n}");
```

```text
con 'Mouse': 1
```

| Para terminar la consulta | Devuelve |
|---|---|
| `.all(&db)` | `Vec<Model>` |
| `.one(&db)` | `Option<Model>` |
| `.count(&db)` | un número |

**Los nombres de columna se comprueban al compilar.** Como `Column` es un enum, un error de escritura no compila:

```rust
.filter(Column::Stok.lt(5))
```

```text
error[E0599]: no variant, associated function, or constant named `Stok` found for enum `tienda::models::_entities::productos::Column` in the current scope
   |
19 |         .filter(Column::Stok.lt(5))
   |                         ^^^^ variant, associated function, or constant not found in `tienda::models::_entities::productos::Column`
   |
help: there is a variant with a similar name
   |
19 |         .filter(Column::Stock.lt(5))
```

Con el SQL escrito a mano (`"WHERE stok < 5"`) te habrías enterado al ejecutar.

Los parámetros siempre se envían por separado, como con `.bind()`: con SeaORM tampoco hay inyección SQL (lección 39).

### 7. Escribir: `ActiveModel`

Para **crear** una fila se rellena un `ActiveModel` y se llama a `insert`:

```rust
let nuevo = ActiveModel {
    nombre: Set("Altavoz".to_string()),
    precio: Set(3500),
    stock: Set(7),
    ..Default::default()
}
.insert(&ctx.db)
.await?;

println!("creado: id {} {} {}", nuevo.id, nuevo.nombre, nuevo.created_at);
```

```text
creado: id 5 Altavoz 2026-12-11 17:11:19 +00:00
```

- Cada campo se envuelve en **`Set(valor)`**: "este campo tiene este valor".
- `..Default::default()` deja el resto **sin indicar** (`id`, `created_at`, `updated_at`): la base de datos los rellena.
- `insert` devuelve el `Model` ya guardado, con su `id` y sus fechas.

Si falta un campo obligatorio, la base de datos lo rechaza:

```rust
ActiveModel { precio: Set(10), stock: Set(1), ..Default::default() }.insert(&ctx.db).await
```

```text
Err(Query(SqlxError(Database(SqliteError { code: 1299, message: "NOT NULL constraint failed: productos.nombre" }))))
```

**Actualizar**: convertir el `Model` en `ActiveModel`, cambiar lo necesario y `update`:

```rust
let mut am: ActiveModel = nuevo.into();
am.stock = Set(6);
let cambiado = am.update(&ctx.db).await?;
println!("stock ahora: {}", cambiado.stock);
```

```text
stock ahora: 6
```

El `UPDATE` que se envía **solo incluye los campos que cambiaste con `Set`**: el `ActiveModel` sabe qué ha cambiado. Por eso existen dos tipos: un `Model` es una fila tal como está; un `ActiveModel` lleva además, campo por campo, si está **cambiado** (`Set`), **sin cambios** (`Unchanged`) o **sin indicar** (`NotSet`).

**Borrar**:

```rust
let r = Entity::delete_by_id(cambiado.id).exec(&ctx.db).await?;
println!("borrados: {}", r.rows_affected);
```

```text
borrados: 1
```

### 8. En un handler: no devolver el modelo tal cual

El controller de productos lista y crea productos con lo visto arriba. Pero no devuelve el `Model` directamente, sino un **DTO** (*Data Transfer Object*: los datos que salen por la API):

```rust
#[derive(Serialize)]
pub struct ProductoDto {
    pub id: i64,
    pub nombre: String,
    pub precio: i64,
    pub stock: i64,
}

impl From<Model> for ProductoDto {
    fn from(m: Model) -> Self {
        Self { id: m.id, nombre: m.nombre, precio: m.precio, stock: m.stock }
    }
}
```

```text
$ curl localhost:5150/api/productos
[{"id":3,"nombre":"Monitor 27\"","precio":30000,"stock":0},{"id":2,"nombre":"Mouse inalámbrico","precio":2000,"stock":2},...]
```

**Por qué:** el `Model` es la forma de la **tabla**; el DTO es la forma de la **API**. Si mañana añades a la tabla una columna interna (un coste de compra, una contraseña en `users`), no se publica por accidente. Y si cambias la tabla, la API puede seguir igual. Es lo que hace `@Exclude()` en NestJS.

`impl From<Model> for ProductoDto` (lección 27) permite convertir con `ProductoDto::from(m)` o, para una lista, `.map(ProductoDto::from)`.

---

## Qué hay en el código

| Nivel | Qué hacer | Qué verás |
|---|---|---|
| 🟢 Básico | Leer la migración [m20261211_072943_productos.rs](../tienda/migration/src/m20261211_072943_productos.rs) y la entidad [_entities/productos.rs](../tienda/src/models/_entities/productos.rs); probar `cargo loco db status` | Migración con `up`/`down` y el `Model` generado (secciones 3–5) |
| 🟡 Intermedio | Leer [models/productos.rs](../tienda/src/models/productos.rs) y añadir un método a `impl Model` | Dónde va tu lógica y el hook `before_save` (sección 5) |
| 🔴 Avanzado | Leer `listar` y `crear` en [controllers/productos.rs](../tienda/src/controllers/productos.rs) y el filtro de [workers/reporte_stock.rs](../tienda/src/workers/reporte_stock.rs) | `find().order_by_asc(...)`, `ActiveModel { ... }.insert(...)`, `filter(Column::Stock.lt(...))`, DTO (secciones 6–8) |

**Del código, lo que no se ha explicado arriba:**
- En `controllers/productos.rs`, `listar` está dentro de `ctx.cache.get_or_insert(...)` (lección 52) y `crear` recibe los datos con `JsonValidateWithMessage` (lección 43). La parte de base de datos es la de las secciones 6 y 7.
- `migration/` es **un crate aparte** dentro del proyecto (con su propio `Cargo.toml`), para que las migraciones se compilen por separado. `migration/src/lib.rs` las lista en orden dentro de `Migrator`, y `src/bin/main.rs` se lo pasa a Loco.
- `// inject-above (do not remove this comment)` en `lib.rs` es una marca que usa el generador para saber dónde añadir la siguiente migración. No hay que borrarla.
- [`_entities/prelude.rs`](../tienda/src/models/_entities/prelude.rs) tiene `pub use super::productos::Entity as Productos;`: un alias para poder escribir `Productos::find()` en vez de `productos::Entity::find()`.

## Si vienes de NestJS / TypeORM

| TypeORM | SeaORM / Loco |
|---|---|
| `@Entity()` class | `#[derive(DeriveEntityModel)] struct Model` en `_entities/` |
| `@Column()` | un campo del `Model` |
| `repo.find()` | `Entity::find().all(&db)` |
| `repo.findOneBy({ id })` | `Entity::find_by_id(id).one(&db)` |
| `repo.find({ where: { stock: LessThan(5) } })` | `Entity::find().filter(Column::Stock.lt(5)).all(&db)` |
| `repo.save(entidad)` (crear) | `ActiveModel { ..., ..Default::default() }.insert(&db)` |
| `repo.save(entidad)` (actualizar) | `let mut am: ActiveModel = m.into(); am.x = Set(...); am.update(&db)` |
| `repo.delete(id)` | `Entity::delete_by_id(id).exec(&db)` |
| `@CreateDateColumn` / `@UpdateDateColumn` | `created_at` / `updated_at`, automáticos |
| `typeorm migration:run` | `cargo loco db migrate` |
| `@BeforeInsert` / `@BeforeUpdate` | `before_save` en `src/models/x.rs` |

## Errores comunes

| Error / problema | Causa | Solución |
|---|---|---|
| `no such table: productos` | No se aplicaron las migraciones | `cargo loco db migrate`, o arrancar con `auto_migrate` |
| `NOT NULL constraint failed` | Falta un `Set` en un campo obligatorio | Rellenar el campo en el `ActiveModel` |
| `no variant ... named X found for enum Column` | Nombre de columna mal escrito | Corregirlo (el compilador sugiere el bueno) |
| Tus cambios en `_entities/` desaparecen | `cargo loco db entities` regenera esa carpeta | Escribir la lógica en `src/models/x.rs` |
| La tabla se llama `gatoes` o `personas` → `personaas` | El generador pluraliza en inglés | Elegir otro nombre, o corregir los nombres a mano |
| La API devuelve campos que no deberían verse | Se devuelve el `Model` directamente | Usar un DTO con los campos públicos |
| Un campo opcional da `expected String, found Option<String>` | La columna admite `NULL` (se generó sin `!`) | Tratarlo como `Option`, o regenerar con `!` |

## Cómo funciona por dentro

**`DeriveEntityModel` genera casi todo.** Del struct `Model` salen, al compilar: `Entity` (la tabla), `Column` (un enum con una variante por columna), `ActiveModel` (cada campo envuelto en un `ActiveValue`: `Set`, `Unchanged` o `NotSet`) y el código que convierte filas en structs. Por eso un nombre de columna incorrecto es un error de compilación.

**El constructor de consultas genera SQL.** `Entity::find().filter(...).order_by_asc(...)` va construyendo una consulta paso a paso (como los adaptadores de iteradores, lección 30) y no hace nada hasta `.all()` o `.one()`, que la convierten en SQL con parámetros y la envían por sqlx.

**`ActiveModel` y los cambios.** Al hacer `update`, SeaORM solo incluye en el `UPDATE` los campos en estado `Set`. Así Rust representa "qué ha cambiado" con tipos, sin objetos que vigilan sus propios cambios en secreto como hace TypeORM.

**Las migraciones van dentro del programa.** El crate `migration` se compila con tu aplicación, así que el ejecutable final sabe migrar su propia base de datos (`cargo loco db migrate`, o al arrancar). La tabla `seaql_migrations` guarda qué migraciones ya se aplicaron.

## Resumen

- Un **ORM** genera el SQL a partir de structs. Loco usa **SeaORM**, construido sobre sqlx.
- Un **modelo** representa un tipo de dato guardado en una tabla. SeaORM lo divide en **`Entity`** (la tabla), **`Model`** (una fila leída), **`ActiveModel`** (una fila para escribir) y **`Column`** (las columnas).
- Una **migración** es un cambio de la estructura de la base de datos, con `up` y `down`. Se aplican en orden con **`cargo loco db migrate`**.
- **`cargo loco generate model producto nombre:string! ...`** crea migración, entidad, archivo del modelo y test. `!` = obligatorio.
- `src/models/_entities/` es **generado** (no se toca); tu lógica va en **`src/models/x.rs`**.
- Leer: `find()`, `find_by_id()`, `filter(Column::X.lt(...))`, `order_by_asc`, y `.all()` / `.one()` / `.count()`.
- Escribir: `ActiveModel { campo: Set(v), ..Default::default() }.insert(...)`; `update`; `delete_by_id(...).exec(...)`.
- En la API, devuelve un **DTO**, no el `Model`.

## Glosario de esta lección

Cada término tiene su ficha con explicación y ejemplos:

[ORM](../../glosario/41-modelos-migraciones/orm.md) · [SeaORM](../../glosario/41-modelos-migraciones/seaorm.md) · [Modelo](../../glosario/41-modelos-migraciones/modelo.md) · [Entidad](../../glosario/41-modelos-migraciones/entidad.md)

Índice completo: [GLOSARIO.md](../../GLOSARIO.md)

---

<!-- nav -->
[← 40 · Primer proyecto con Loco](40-primer-proyecto.md) · [Índice](../../README.md#hoja-de-ruta) · [42 · CRUD con scaffold →](42-scaffold-crud.md)
<!-- /nav -->

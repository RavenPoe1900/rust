# 54 · Vistas en el servidor con Tera

> Código de la lección: [tienda/src/controllers/tienda_web.rs](../tienda/src/controllers/tienda_web.rs) · [tienda/assets/views/tienda/index.html](../tienda/assets/views/tienda/index.html) · [tienda/src/initializers/view_engine.rs](../tienda/src/initializers/view_engine.rs)
> Probar (con el servidor arrancado): abrir `http://localhost:5150/tienda` en el navegador

<!-- nav -->
[← 53 · Middlewares](53-middlewares.md) · [Índice](../../README.md#hoja-de-ruta) · [55 · Actualizaciones en vivo: Turbo Streams sobre SSE →](55-live-updates-sse.md)
<!-- /nav -->

## Qué vas a aprender

- la diferencia entre devolver **JSON** (una API) y devolver **HTML** (una página);
- qué es el **renderizado en el servidor** (SSR) y cuándo conviene;
- qué es una **vista** y dónde viven en Loco (`assets/views/`);
- cómo un handler devuelve una página: **`format::render().view(...)`** y `data!`;
- Tera a fondo: variables, **filtros**, condiciones, bucles (con `loop` y `{% else %}`), **herencia** de plantillas;
- por qué Tera **escapa el HTML** y cómo eso evita ataques XSS;
- textos en varios idiomas (**i18n**) con la función `t`.

Usa lo visto en las lecciones [50](50-mailers.md) (plantillas Tera, `{{ }}` y `{% %}`) y [41](41-modelos-migraciones.md) (consultas).

---

## Conceptos desde cero

### 1. JSON o HTML

Hasta ahora, la tienda devolvía **JSON**: datos para que otro programa (un frontend en React, una app móvil) los convierta en una página.

```text
GET /api/productos  →  [{"id":3,"nombre":"Monitor 27\"","precio":30000,"stock":0}, ...]
```

Pero el servidor también puede devolver **la página ya hecha**, en **HTML**, lista para que el navegador la muestre:

```text
GET /tienda  →  <ul><li>Monitor 27" · $30000 <strong>(agotado)</strong></li> ...</ul>
```

A esto se le llama **renderizado en el servidor** (*server-side rendering*, **SSR**): el servidor rellena una plantilla HTML con los datos y envía el resultado.

**Analogía:** un restaurante puede darte los ingredientes y la receta (JSON: el frontend "cocina" la página) o el plato ya preparado (HTML: la página llega hecha).

| | API JSON + frontend aparte | HTML desde el servidor (SSR) |
|---|---|---|
| Quién construye la página | el navegador, con JavaScript | el servidor |
| Proyectos | dos (backend y frontend) | uno |
| Primera carga | más lenta (descargar JS, luego pedir datos) | rápida: llega la página hecha |
| Buscadores (Google) | tienen que ejecutar el JS | leen el HTML directamente |
| Interactividad | muy rica | más limitada (se amplía con Turbo, lección 55) |

Una misma aplicación puede tener las dos cosas: aquí, `/api/productos` (JSON) y `/tienda` (HTML) leen los mismos datos.

### 2. Una vista: plantilla HTML en `assets/views/`

Una **vista** es una plantilla HTML con huecos de Tera (como las de los correos de la lección 50). En Loco viven en **`assets/views/`**. [`assets/views/tienda/index.html`](../tienda/assets/views/tienda/index.html):

```html
<!doctype html>
<html lang="es">
<head>
  <meta charset="utf-8">
  <title>Tienda · Lección 54</title>
</head>
<body>
  <h1>Productos</h1>
  <ul id="lista-productos">
    {% for p in productos %}
      <li id="producto_{{ p.id }}">{{ p.nombre }} · ${{ p.precio }}
        {% if p.stock == 0 %}<strong>(agotado)</strong>{% elif p.stock < 5 %}<em>(quedan {{ p.stock }})</em>{% endif %}
      </li>
    {% else %}
      <li>No hay productos. Ejecuta <code>cargo loco db seed</code>.</li>
    {% endfor %}
  </ul>
</body>
</html>
```

(La versión del proyecto tiene además un `<script>` y un `<turbo-stream-source>` para la lección 55.)

### 3. El handler: `format::render().view(...)`

[`controllers/tienda_web.rs`](../tienda/src/controllers/tienda_web.rs):

```rust
async fn pagina(ViewEngine(v): ViewEngine<TeraView>, State(ctx): State<AppContext>) -> Result<Response> {
    let productos = Entity::find().order_by_asc(Column::Nombre).all(&ctx.db).await?;
    format::render().view(&v, "tienda/index.html", data!({ "productos": productos }))
}

pub fn routes() -> Routes {
    Routes::new().prefix("/tienda").add("/", get(pagina))
}
```

- **`ViewEngine(v): ViewEngine<TeraView>`** es un extractor (lección 38) que da acceso al **motor de plantillas**: el objeto que carga las vistas y las rellena.
- Se consultan los productos, igual que en la API.
- **`format::render().view(&v, "tienda/index.html", data!({...}))`**: rellena la vista (la ruta es relativa a `assets/views/`) con los datos y devuelve una respuesta HTML (`content-type: text/html; charset=utf-8`).
- **`data!({ ... })`** es como `json!` (lección 34): construye los datos para la plantilla. Aquí `productos` es la lista de `Model`, que es `Serialize`; en la plantilla, `p.nombre`, `p.stock`... son sus campos.

El HTML **real** que devuelve el servidor:

```html
  <ul id="lista-productos">
    
      <li id="producto_3">Monitor 27&quot; · $30000
        <strong>(agotado)</strong>
      </li>
    
      <li id="producto_2">Mouse inalámbrico · $2000
        <em>(quedan 2)</em>
      </li>
    
      <li id="producto_1">Teclado mecánico · $5000
        
      </li>
    
      <li id="producto_4">Webcam · $800
        <em>(quedan 4)</em>
      </li>
    
  </ul>
```

Fíjate en `Monitor 27&quot;`: las comillas del nombre se han **escapado** (sección 6). Las líneas en blanco son los espacios alrededor de las etiquetas `{% %}`; el navegador las ignora.

### 4. Tera a fondo

Todos estos ejemplos se han ejecutado con el motor de Loco y estos datos:

```rust
json!({
    "nombre": "Ana", "edad": 30, "gustos": ["café", "té", "mate"], "dir": {"ciudad": "Bogotá"},
    "precio": 123456, "vacia": [],
    "productos": [{"nombre":"Mouse","stock":2},{"nombre":"Monitor","stock":0},{"nombre":"Teclado","stock":12}],
    "peligroso": "<script>alert('hola')</script>"
})
```

**Variables**: con `.` para campos y `[n]` para posiciones de una lista.

```text
Hola {{ nombre }}. Tienes {{ edad }} años. Primer gusto: {{ gustos[0] }}. Ciudad: {{ dir.ciudad }}.
```
```text
Hola Ana. Tienes 30 años. Primer gusto: café. Ciudad: Bogotá.
```

**Filtros**: transforman un valor con `|`. Se pueden encadenar.

```text
{{ nombre | upper }} | {{ nombre | length }} letras | {{ precio / 100 | round(precision=2) }} | {{ gustos | join(sep=", ") }} | {{ apodo | default(value="(sin apodo)") }}
```
```text
ANA | 3 letras | 1234.56 | café, té, mate | (sin apodo)
```

`default` da un valor de reserva cuando la variable no existe (`apodo` no está en los datos).

**Condiciones**: `if`, `elif` (si no, si...), `else`.

```text
{% for p in productos %}{{ p.nombre }}: {% if p.stock == 0 %}agotado{% elif p.stock < 5 %}quedan {{ p.stock }}{% else %}disponible{% endif %}
{% endfor %}
```
```text
Mouse: quedan 2
Monitor: agotado
Teclado: disponible
```

**Bucles**: dentro de un `for` existe la variable **`loop`** (`loop.index` empieza en 1, `loop.first`, `loop.last`). Y un `for` puede tener **`{% else %}`**, que se usa si la lista está **vacía**.

```text
{% for g in gustos %}{{ loop.index }}. {{ g }}{% if loop.last %}.{% else %}, {% endif %}{% endfor %}
{% for x in vacia %}{{ x }}{% else %}(lista vacía){% endfor %}
```
```text
1. café, 2. té, 3. mate.
(lista vacía)
```

**Herencia**: para no repetir la cabecera y el pie en cada página, se escribe una plantilla **base** con **bloques** que las páginas **hijas** rellenan.

```html
<!-- base.html -->
<html><title>{% block titulo %}Mi tienda{% endblock %}</title><body>{% block contenido %}{% endblock %}</body></html>
```
```html
<!-- hija.html -->
{% extends "demo/base.html" %}{% block titulo %}Ofertas{% endblock %}{% block contenido %}<p>Hoy 2x1</p>{% endblock %}
```
```text
<html><title>Ofertas</title><body><p>Hoy 2x1</p></body></html>
```

También existe `{% include "parcial.html" %}` para insertar un trozo común (un menú, por ejemplo).

### 5. Cuando la plantilla está mal

**Una variable que no está en los datos** da error al renderizar (y la página responde 500):

```text
ERROR: error: Variable `nombre` is not defined. Available variables: edad
 --> demo/variables.html:1:9
  |
1 | Hola {{ nombre }}. Tienes {{ edad }} años. ...
  |         ^^^^^^
```

El mensaje dice qué variables **sí** hay. Si un valor puede faltar, usa `default` o `{% if nombre %}`.

**Una plantilla que no existe:**

```text
ERROR: Template 'demo/noexiste.html' not found
```

**Un error de sintaxis** (un `{% for %}` sin `{% endfor %}`) se detecta **al cargar** las plantillas, es decir, al arrancar el servidor:

```text
Tera(Error { kind: SyntaxError(ReportError { message: "Unexpected end of input", filename: "demo/roto.html", ... }) })
```

### 6. Escapado: Tera te protege de XSS

¿Qué pasa si un producto se llama `<script>alert('hola')</script>`? Si se pegase tal cual en la página, el navegador **ejecutaría** ese script: cualquiera que pudiese crear un producto podría ejecutar código en el navegador de todos los visitantes (robar sesiones, cambiar la página...). A este ataque se le llama **XSS** (*Cross-Site Scripting*).

Tera **escapa** automáticamente todo lo que muestra con `{{ }}`: convierte los caracteres especiales de HTML en su forma "de texto".

```text
{{ peligroso }}
{{ peligroso | safe }}
```
```text
&lt;script&gt;alert(&#39;hola&#39;)&lt;/script&gt;
<script>alert('hola')</script>
```

- La primera línea es **texto**: el navegador muestra `<script>alert('hola')</script>` en pantalla, pero no lo ejecuta.
- El filtro **`safe`** desactiva el escapado: úsalo **solo** con HTML que hayas generado tú, **nunca** con datos de usuarios.

Es lo que pasó con `Monitor 27"` → `Monitor 27&quot;`.

### 7. Varios idiomas: la función `t`

Para una web en varios idiomas no se escriben los textos en la plantilla, sino una **clave** que se traduce. Este proyecto usa **Fluent**: los textos están en `assets/i18n/<idioma>/main.ftl`:

```text
# assets/i18n/en-US/main.ftl          # assets/i18n/de-DE/main.ftl
hello-world = Hello World!            hello-world = Hallo Welt!
greeting = Hello { $name }!           greeting = Hallochen { $name }!
```

En la vista, la función **`t`** busca la clave en el idioma pedido. [`assets/views/home/hello.html`](../tienda/assets/views/home/hello.html) (servida en `/`):

```text
{{ t(key="hello-world", lang="en-US") }},
{{ t(key="hello-world", lang="de-DE") }}
```
```text
Hello World!,
Hallo Welt!
```

La función `t` la registra [`initializers/view_engine.rs`](../tienda/src/initializers/view_engine.rs) al crear el motor. A esto se le llama **i18n** (*internationalization*: una "i", 18 letras, una "n").

---

## Qué hay en el código

| Nivel | Qué hacer | Qué verás |
|---|---|---|
| 🟢 Básico | Abrir `http://localhost:5150/tienda` y leer [index.html](../tienda/assets/views/tienda/index.html) y `pagina` en [tienda_web.rs](../tienda/src/controllers/tienda_web.rs) | Una vista, `format::render().view` y `data!` (secciones 2 y 3) |
| 🟡 Intermedio | Añadir a la vista el total de productos con `{{ productos \| length }}` y un filtro `upper` | Filtros, condiciones y bucles (sección 4) |
| 🔴 Avanzado | Leer [view_engine.rs](../tienda/src/initializers/view_engine.rs) y [hello.html](../tienda/assets/views/home/hello.html); añadir una clave a los dos `main.ftl` | El motor de plantillas y la i18n (sección 7) |

**Del código, lo que no se ha explicado arriba:**
- [`initializers/view_engine.rs`](../tienda/src/initializers/view_engine.rs) es un **initializer**: código que Loco ejecuta al arrancar (se registra en `Hooks::initializers` de `app.rs`). Crea el motor Tera, le añade la función `t` si existe la carpeta `assets/i18n`, y lo añade al router como `Extension` para que el extractor `ViewEngine` lo encuentre.
- `GET /tienda/stream` y el `<turbo-stream-source>` de la vista son de la lección 55.
- El test `l36_vista_tera` en [tests/requests/lecciones.rs](../tienda/tests/requests/lecciones.rs) carga los fixtures y comprueba que el HTML contiene `Teclado mecánico`, `(agotado)` y `(quedan 2)`.
- En desarrollo, las vistas se leen de `assets/views/` al arrancar; para meterlas dentro del binario (como los correos), Loco tiene la feature `embedded_assets`.

## Si vienes de NestJS

| NestJS (Express) | Loco |
|---|---|
| `app.setViewEngine('hbs')` | `initializers/view_engine.rs` (Tera) |
| `@Render('tienda/index')` + `return { productos }` | `format::render().view(&v, "tienda/index.html", data!({ "productos": productos }))` |
| `views/` | `assets/views/` |
| Handlebars `{{#each}}` / `{{#if}}` | Tera `{% for %}` / `{% if %}` |
| `{{{ html }}}` (sin escapar) | `{{ html \| safe }}` |
| `nestjs-i18n` | Fluent + función `t` |

## Errores comunes

| Error / problema | Causa | Solución |
|---|---|---|
| `Template 'x.html' not found` | Ruta mal escrita, o fuera de `assets/views/` | La ruta es relativa a `assets/views/` |
| `Variable x is not defined` | No se pasó en `data!` (o el nombre no coincide) | Pasarla, o usar `default(value=...)` |
| `Unexpected end of input` al arrancar | Falta un `{% endfor %}`, `{% endif %}` o `{% endblock %}` | Cerrar la etiqueta |
| Se ve `&lt;b&gt;` en vez de negrita | Tera escapó el HTML | Si es HTML tuyo y seguro, `\| safe` |
| Un usuario consigue ejecutar un script | Se usó `\| safe` con datos de usuarios | Quitar `safe` |
| Cambié la vista y no se ve | Se cargan al arrancar | Reiniciar el servidor (o `cargo loco watch`) |

## Cómo funciona por dentro

**El motor se crea una vez.** Al arrancar, el initializer lee todas las plantillas de `assets/views/`, las **compila** (las analiza y las convierte en una estructura lista para rellenar) y guarda el motor. Por eso los errores de sintaxis salen al arrancar, y por eso renderizar es rápido: solo falta rellenar los huecos.

**Los datos pasan por JSON.** `data!({...})` crea un valor JSON; Tera lo usa como "contexto" de la plantilla. Cualquier tipo `Serialize` sirve, y en la plantilla se accede a sus campos por nombre.

**El controller no depende de Tera.** `format::render().view` acepta cualquier motor que implemente el trait `ViewRenderer`. Tera es el que trae Loco, pero se podría cambiar sin tocar los handlers.

## Resumen

- **SSR**: el servidor rellena una plantilla HTML con los datos y envía la página hecha. Puede convivir con la API JSON.
- Las **vistas** son plantillas Tera en **`assets/views/`**.
- Handler: extractor **`ViewEngine<TeraView>`** + **`format::render().view(&v, "ruta.html", data!({...}))`**.
- Tera: `{{ x }}`, `{{ x.campo }}`, filtros `| upper`, `| default(...)`; `{% if %}/{% elif %}/{% else %}`; `{% for %}` con `loop.index` y `{% else %}` para listas vacías; herencia con `{% extends %}` y `{% block %}`.
- Tera **escapa** el HTML por defecto y así evita **XSS**. `| safe` solo con HTML de confianza.
- Textos en varios idiomas con **`t(key=..., lang=...)`** y archivos Fluent en `assets/i18n/`.

## Glosario de esta lección

Cada término tiene su ficha con explicación y ejemplos:

[Vista](../../glosario/54-vistas-tera/vista.md) · [SSR](../../glosario/54-vistas-tera/ssr.md)

Índice completo: [GLOSARIO.md](../../GLOSARIO.md)

---

<!-- nav -->
[← 53 · Middlewares](53-middlewares.md) · [Índice](../../README.md#hoja-de-ruta) · [55 · Actualizaciones en vivo: Turbo Streams sobre SSE →](55-live-updates-sse.md)
<!-- /nav -->

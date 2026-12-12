# Tera

> Lección [50 · Mailers](../../loco/lecciones/50-mailers.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

**Tera** es el lenguaje de plantillas que usa Loco (parecido a Jinja de Python o Handlebars de JS). `{{ valor }}` muestra un valor; `{% for x in lista %}...{% endfor %}` y `{% if ... %}...{% endif %}` añaden lógica; los filtros transforman valores: `{{ nombre | upper }}`.

## Ejemplos

```html
<h1>Hola {{ nombre | capitalize }}</h1>
{% if productos | length > 0 %}
  <ul>
  {% for p in productos %}
    <li>{{ p.nombre }} — {{ p.precio }} €</li>
  {% endfor %}
  </ul>
{% else %}
  <p>No hay productos.</p>
{% endif %}
```

## Para profundizar

Tera es un motor de plantillas para Rust inspirado en Jinja2 y Django. Las plantillas se cargan y compilan en ejecución (no son código Rust), y se renderizan con un contexto serializable con serde.

- **Sintaxis**: `{{ expresión }}` (salida), `{% sentencia %}` (`if`, `for`, `set`, `block`, `extends`, `include`, `macro`) y `{# comentario #}`.
- **Filtros y funciones**: `{{ precio | round(precision=2) }}`, `| date(format="%d/%m/%Y")`, `| length`, `| default(value="-")`, `| safe`, además de filtros propios registrados desde Rust.
- **Escapado**: automático para extensiones `.html`, `.htm` y `.xml`.
- **En Loco**: vistas (`assets/views`), plantillas de email (`.t`) y preprocesado de los archivos de configuración YAML. En desarrollo, las vistas se recargan sin recompilar.
- **Alternativas**: motores que se verifican al compilar, como `askama` o `maud`, que detectan errores antes de ejecutar a cambio de menos flexibilidad.

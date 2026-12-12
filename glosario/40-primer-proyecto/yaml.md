# YAML

> Lección [40 · Primer proyecto con Loco](../../loco/lecciones/40-primer-proyecto.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

**YAML** es un **formato de texto para configuración** donde la **sangría** (los espacios al principio de la línea) indica qué va dentro de qué:

```yaml
server:
  port: 5150
  host: http://localhost
workers:
  mode: BackgroundAsync
```

Es como un JSON sin llaves ni comillas: lo anterior equivale a `{"server": {"port": 5150, "host": "..."}, "workers": {"mode": "..."}}`.

Loco lo usa para `config/*.yaml` y para los datos iniciales (*seeds*). Cuidado: la sangría se hace con **espacios**, nunca con tabuladores.

## Ejemplos

```yaml
server:
  port: 5150
  host: http://localhost
database:
  uri: {{ get_env(name="DATABASE_URL", default="sqlite://tienda.sqlite?mode=rwc") }}
```

## Para profundizar

YAML (*YAML Ain't Markup Language*) es un formato de serialización legible, basado en la sangría, y un superconjunto de JSON. Representa mapas (`clave: valor`), secuencias (`- elemento`) y escalares.

- **Sangría**: solo espacios (los tabuladores son inválidos), y la estructura depende de ellos, lo que es fuente frecuente de errores.
- **Inferencia de tipos de escalares**: `yes`, `no`, `on` y `off` pueden interpretarse como booleanos en YAML 1.1 (el "problema de Noruega", donde `NO` se lee como `false`), y `0123` puede leerse como octal. Ante la duda, conviene entrecomillar.
- **En Loco**: los archivos de `config/` se procesan primero como plantillas **Tera** (`{{ get_env(...) }}`) y después se deserializan con serde en el struct de configuración, que valida claves y tipos.

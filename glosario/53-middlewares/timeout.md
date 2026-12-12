# Timeout

> Lección [53 · Middlewares](../../loco/lecciones/53-middlewares.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

Un **timeout** (tiempo de espera máximo) corta una operación que tarda demasiado. En Loco, el middleware `timeout_request` corta las peticiones que superan el tiempo configurado (en milisegundos) y responde `408 Request Timeout`, para que una petición colgada no ocupe el servidor indefinidamente.

## Ejemplos

```yaml
server:
  middlewares:
    timeout_request:
      enable: true
      timeout: 5000     # milisegundos → si tarda más, 408 Request Timeout
```

## Para profundizar

Un *timeout* es el límite máximo de tiempo que se permite a una operación. En un servidor HTTP, el *timeout* de petición cancela el handler si no responde a tiempo y devuelve un error (`408 Request Timeout` o `503`, según la implementación).

- **Por qué es necesario**: sin límites, las peticiones lentas (una dependencia caída o una consulta sin índice) acumulan conexiones, memoria y conexiones del pool hasta agotar el servicio (fallo en cascada).
- **Cancelación en async**: al expirar, se hace drop del Future del handler, que se detiene en su siguiente `.await`. El código debe tolerar la cancelación: el trabajo a medias no debe dejar el estado inconsistente (para eso sirven las transacciones).
- **Capas**: *timeout* total de la petición (middleware), de adquisición de conexión al pool, de consulta en la base de datos y de cada llamada a servicios externos (`reqwest::Client::timeout`). Cada nivel debe ser más corto que el que lo envuelve.

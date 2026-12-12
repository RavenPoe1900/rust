# Framework

> Lección [40 · Primer proyecto con Loco](../../loco/lecciones/40-primer-proyecto.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

Un **framework** es un **esqueleto de aplicación ya organizado**: trae la estructura de carpetas, las piezas más comunes ya conectadas (servidor, base de datos, configuración, login...) y unas **convenciones** sobre dónde va cada cosa. Tú escribes solo la parte propia de tu aplicación.

Es como recibir una casa con la estructura, la electricidad y la fontanería hechas: tú decides las habitaciones y los muebles.

Una **librería** es una pieza que tú llamas cuando la necesitas (Axum, serde); un **framework** te da el marco y es él quien llama a tu código (tus controllers, tus hooks). Ejemplos: NestJS (JS), Rails (Ruby), Loco (Rust).

## Ejemplos

```text
Librería:   tu código llama a la librería        (axum, serde)
Framework:  el framework llama a tu código       (Loco llama a tus controllers, workers...)
```

## Para profundizar

Un framework es una infraestructura de software que define la arquitectura de una aplicación y controla su flujo de ejecución: el código del desarrollador se integra en puntos de extensión predefinidos y es el framework quien lo invoca. Este principio se conoce como **inversión de control** (*Hollywood principle: don't call us, we'll call you*).

- **Frente a una librería**: con una librería, tu código decide cuándo llamarla; con un framework, el framework decide cuándo llamar a tu código.
- **Qué aporta**: estructura de proyecto, convenciones, ciclo de vida (arranque, configuración, apagado) e integración de componentes transversales (persistencia, autenticación, tareas en segundo plano, observabilidad).
- **Coste**: acoplamiento a sus abstracciones y una curva de aprendizaje; desviarse de sus convenciones suele ser costoso.

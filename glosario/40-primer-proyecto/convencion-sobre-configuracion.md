# Convención sobre configuración

> Lección [40 · Primer proyecto con Loco](../../loco/lecciones/40-primer-proyecto.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

**Convención sobre configuración** significa que, si sigues los **nombres y carpetas** que espera el framework, las cosas **funcionan sin configurarlas a mano**.

En Loco: los controllers van en `src/controllers/`, los modelos en `src/models/`, la configuración de cada entorno en `config/<entorno>.yaml`, un modelo `producto` usa la tabla `productos`... Si respetas eso, no tienes que escribir el código que lo conecta todo.

A cambio de seguir las reglas, te ahorras mucho código repetitivo, y cualquiera que conozca Loco sabe dónde buscar cada cosa en tu proyecto. Es la idea central de Ruby on Rails.

## Ejemplos

```text
src/
  controllers/productos.rs   ← rutas /api/productos
  models/productos.rs        ← lógica del modelo
  models/_entities/          ← generado desde la BD
  workers/                   ← trabajos en segundo plano
config/development.yaml      ← configuración por entorno
```

## Para profundizar

Convención sobre configuración (CoC) es un principio de diseño por el que el framework asume valores por defecto razonables (nombres, ubicaciones, correspondencias) y solo exige configuración explícita cuando el desarrollador se aparta de ellos.

- **En Loco**: el nombre del modelo determina la tabla, la entidad y el controller; los fixtures se buscan en `src/fixtures/`; las vistas en `assets/views/`; la configuración en `config/<entorno>.yaml`.
- **Ventajas**: menos código repetitivo, proyectos homogéneos (cualquier desarrollador sabe dónde está cada cosa) y generadores que pueden escribir código directamente en el lugar correcto.
- **Inconveniente**: comportamiento "mágico" para quien desconoce las convenciones. Seguirlas es casi siempre más barato que configurar lo contrario.

# UTC

> Lección [48 · Scheduler (tareas programadas)](../../loco/lecciones/48-scheduler.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

**UTC** (*Tiempo Universal Coordinado*) es la hora de referencia mundial, sin zonas horarias ni cambios de horario de verano. Cada país tiene un desfase respecto a ella: Colombia es UTC−5 (cuando en UTC son las 17:00, en Colombia son las 12:00). Los servidores y los horarios cron de Loco trabajan en UTC.

## Ejemplos

```text
Quiero las 9:00 en Bogotá (UTC-5)  →  schedule: "0 0 14 * * * *"
```

## Para profundizar

UTC (Tiempo Universal Coordinado) es la escala de tiempo de referencia mundial: no tiene zona horaria ni horario de verano, y de ella se derivan todas las horas locales mediante un desfase (UTC−5, UTC+1...).

- **En backend**: las marcas de tiempo se almacenan y procesan en UTC (`TIMESTAMPTZ` en Postgres, `chrono::DateTime<Utc>`) y se convierten a la hora local solo al presentarlas al usuario.
- **Horario de verano (DST)**: las zonas con DST cambian de desfase dos veces al año; una tarea "a las 9:00 locales" no corresponde siempre a la misma hora UTC. Para respetar la hora local se necesita una librería de zonas horarias (`chrono-tz`).
- **Scheduler**: los horarios cron de Loco se interpretan en UTC, así que hay que convertir la hora local deseada y revisar los cambios de horario.

# Cron

> Lección [48 · Scheduler (tareas programadas)](../../loco/lecciones/48-scheduler.md) · [← términos de esta lección](README.md) · [Glosario completo](../../GLOSARIO.md)

**Cron** es un formato para escribir horarios con campos separados por espacios, uno por unidad de tiempo. En Loco tiene **7 campos** (el año es opcional): `segundo minuto hora día-del-mes mes día-de-la-semana año`. `*` significa "cualquiera" y `*/5` "cada 5". Ejemplo: `0 0 9 * * Mon *` = los lunes a las 9:00:00. Se interpreta en **UTC**.

## Ejemplos

```text
┌ seg ┬ min ┬ hora ┬ día ┬ mes ┬ día-sem ┬ año
0      0     9      *     *     Mon       *     → lunes a las 9:00
0      */15  *      *     *     *         *     → cada 15 minutos
0      0     0      1     *     *         *     → el día 1 de cada mes a medianoche
```

## Para profundizar

Una expresión cron especifica un calendario recurrente mediante campos de tiempo. El cron clásico de Unix tiene 5 campos (minuto, hora, día del mes, mes, día de la semana); Loco usa el formato extendido de 6 o 7 campos, con **segundos** al principio y **año** opcional al final.

- **Operadores**: `*` (cualquiera), `,` (lista: `1,15`), `-` (rango: `Mon-Fri`), `/` (paso: `*/15`). Los días y meses admiten nombres en inglés (`Mon`, `Jan`).
- **Error común**: confundir el orden de los campos entre el formato de 5 (Unix) y el de 6 o 7 (con segundos). `0 9 * * *` no significa lo mismo en ambos.
- **Alternativa en Loco**: expresiones en lenguaje natural (`every 5 minutes`, `every day at 9:00`).
- **Verificación**: herramientas como crontab.guru (para 5 campos) ayudan a validar las expresiones antes de desplegar.

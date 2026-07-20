# Lab 1: Filling any polygon

Algoritmo de relleno de polígonos de más de 4 puntos (scanline con regla
even-odd), implementado en Rust.

## Estructura

- `src/geometry.rs`: primitivas `Point`, `Contour` y `Shape` (una figura
  puede tener varios contornos, por ejemplo un contorno exterior y un
  agujero).
- `src/fill.rs`: algoritmo de relleno por scanline. Para cada línea de
  barrido calcula las intersecciones con todos los contornos de la figura
  y rellena por pares (regla even-odd), lo que hace que un contorno
  interior se comporte automáticamente como un agujero sin pintar.
- `src/draw.rs`: dibuja el contorno de cada polígono con el algoritmo de
  Bresenham, usando el color de línea correspondiente.
- `src/main.rs`: define los 5 polígonos del laboratorio (el polígono 4
  con el polígono 5 como agujero) y exporta el resultado a `out.png`.

## Cómo correrlo

```bash
cargo run
```

Esto genera `out.png` (800x450) en la raíz del proyecto con los 5
polígonos rellenados de sus colores correspondientes.

# Brasa (experimental)

Panel ligero y nativo en Rust para gráficas AMD Radeon en Windows. Usa ADLX, la
API pública de AMD que ya instala el driver. Sin publicidad, sin telemetría y sin
conexión a internet.

> Versión 0.1.0, preliminar. Probada únicamente en una RX 6600. No sustituye
> todavía a AMD Software.

## Qué hace

- Métricas en vivo: uso, temperaturas, consumo, frecuencias, memoria, ventilador, voltaje, CPU y RAM. Los FPS, solo cuando el driver los informa.
- Estado de las funciones de gráficos, vídeo, pantalla y ajuste de GPU que ofrece el driver.
- Interruptores globales: Anti-Lag, Chill, Boost, RIS, RSR, AFMF, Enhanced Sync, límite de FPS, antialiasing morfológico y filtrado anisótropo. El resto se muestra, pero aún no se puede cambiar.
- Al cerrar la ventana queda en la bandeja sin consultar la gráfica. Para salir: clic derecho, Salir.

## Pendiente

1. Niveles e intensidades de los ajustes gráficos, y ajustes de pantalla.
2. Perfiles por juego.
3. Ventilador, potencia, frecuencia y voltaje, con vuelta a los valores de fábrica.
4. Grabación y superposición en juego. ADLX no las ofrece, hay que hacerlas aparte.

## Compilar

Necesita Rust, las herramientas de C++ de Visual Studio y el driver de AMD.

```powershell
cargo build --release
```

Si la ruta de la carpeta es muy larga, define antes `CARGO_TARGET_DIR` con una corta.
`brasa.exe --probe` escribe el diagnóstico en la consola y `brasa.exe --set "Anti-Lag" on`
cambia un interruptor.

`src/adlx/sys.rs` se genera con `tools/gen_adlx.py` desde las cabeceras del
[SDK ADLX](https://github.com/GPUOpen-LibrariesAndSDKs/ADLX), con licencia MIT
(ver `LICENSE-ADLX.txt`).

Proyecto independiente, sin relación con AMD. AMD y Radeon son marcas de Advanced Micro Devices, Inc.

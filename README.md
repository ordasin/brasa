# Brasa

**Un panel ligero para tarjetas gráficas AMD Radeon en Windows, hecho en Rust.**

> **Versión experimental (0.5.1).** Solo se ha probado en una Radeon RX 6600 con
> Windows 11. Todavía no hace todo lo que hace AMD Software: Adrenalin.

![Página de gráficos de Brasa](docs/graficos.png)

## Qué es

Cuando tienes una gráfica AMD, lo normal es usar AMD Software: Adrenalin para ver
la temperatura o activar funciones como Anti-Lag. Es un programa muy completo,
pero también grande.

Brasa ofrece lo más usado de ese panel en un solo archivo de unos 5 MB: ver cómo
va tu gráfica y encender o apagar sus funciones. No tiene anuncios, no pide
cuenta, no recoge datos y no se conecta a internet.

**Brasa no sustituye al driver.** El driver es lo que hace funcionar la gráfica y
tiene que seguir instalado. Brasa es otra ventana para manejarlo.

## Cómo probarla

1. Descarga `brasa.exe` desde [Versiones](https://github.com/ordasin/brasa/releases).
2. Ábrela. No hay que instalar nada, solo tener el driver de AMD.

El archivo no está firmado, así que Windows puede avisar de que no conoce al autor.
Si prefieres no fiarte de un `.exe`, puedes [compilarla tú](#cómo-compilarla).

En [Cambios](CHANGELOG.md) está explicado qué trae cada versión.

## Qué puedes hacer

### Ver tu gráfica en directo

| Dato | Para qué sirve |
| --- | --- |
| Utilización | Cuánto está trabajando la gráfica |
| Temperatura y punto caliente | La media del chip y su zona más caliente |
| Consumo | Vatios que está gastando |
| Velocidad del reloj y voltaje | A qué ritmo trabaja y con cuánta tensión |
| Ventilador | Vueltas por minuto; 0 es normal si está fría |
| Memoria de la GPU | Cuánta memoria de vídeo está ocupada |
| CPU y RAM | Uso del procesador y de la memoria del PC |
| FPS | Fotogramas por segundo, solo si el driver los da |

Puedes elegir cada cuánto se actualizan, ocultar grupos y **guardar un registro**
en un archivo CSV, que se abre con Excel, en `Documentos\Brasa`.

### Encender y apagar funciones

| Función | Qué hace |
| --- | --- |
| Anti-Lag | Acorta el tiempo entre que mueves el ratón y lo ves en pantalla |
| Boost | Baja la resolución en movimientos rápidos para ganar fluidez |
| Chill | Baja los FPS cuando no te mueves, para gastar y calentar menos |
| Nitidez de imagen (RIS) | Realza los detalles |
| Super Resolution (RSR) | Agranda juegos que se dibujan a menor resolución |
| Fluid Motion Frames (AFMF) | Crea fotogramas intermedios para que se vea más fluido |
| Enhanced Sync | Reduce los cortes de imagen con poco retraso |
| Límite de FPS (FRTC) | Pone un tope de fotogramas por segundo |
| Antialiasing morfológico | Suaviza los bordes dentados |
| Filtrado anisótropo | Mejora las texturas vistas de lado |
| FreeSync | Sincroniza el monitor con la gráfica |
| Superresolución virtual (VSR) | Dibuja por encima de la resolución del monitor |
| FSR forzado por el driver | Usa una versión más reciente de FSR en juegos compatibles |
| Escalado por GPU y por enteros | Decide cómo se amplía la imagen |

Al activar algunas aparece debajo su nivel. Puedes arrastrarlo, escribir el número
o usar las flechas del teclado:

| Función | Qué ajustas |
| --- | --- |
| Boost | Hasta qué resolución puede bajar |
| Chill | FPS mínimos y máximos |
| Nitidez de imagen (RIS) | Intensidad |
| Super Resolution (RSR) | Nitidez |
| Límite de FPS (FRTC) | FPS máximos |
| Filtrado anisótropo | Nivel, de 2x a 16x |

Los límites de cada nivel los marca el driver, así que dependen de tu gráfica.

### Elegir modos y color

| Ajuste | Qué eliges |
| --- | --- |
| Sincronización vertical | Encendida, apagada o lo que pida el juego |
| Antialiasing | Lo que pida el juego, mejorarlo o anularlo con tu nivel y método |
| Teselación | Automática, la del juego o un nivel máximo |
| Modo de escalado | Mantener la proporción, llenar la pantalla o centrar |
| Profundidad y formato de color | Solo los que admite tu monitor; la pantalla parpadea al cambiarlos |
| Color personalizado | Temperatura, brillo, tono, contraste y saturación, con botón para restablecer |
| Caché de sombreadores | Botón para borrarla si un juego va a tirones; pide confirmación |

Si tu gráfica o tu monitor no admiten una función, Brasa lo indica y no muestra
el interruptor.

### Un perfil para cada juego

![Perfiles por juego](docs/juegos.png)

En **Juegos** puedes agregar un programa que tengas abierto o buscar su archivo, y
elegir qué ajustes gráficos quieres solo para él. Los de pantalla y Super Resolution
(RSR) son siempre generales.

- Al abrir el juego, Brasa pone los ajustes de su perfil.
- Al cerrarlo, o al salir de Brasa, devuelve los que tenías.
- Lo que cambies a mano mientras juegas se queda como lo dejaste.
- Si el equipo se apaga de golpe, tus ajustes vuelven la próxima vez que abras Brasa.

Brasa tiene que estar abierta, aunque sea junto al reloj. Para saber si un juego
está en marcha solo mira la lista de programas de Windows: no lee ni modifica el
juego. Algunos juegos solo leen estos ajustes al arrancar; si no notas el cambio,
reinicia el juego con Brasa abierta. Si hay dos juegos con perfil abiertos, manda
el primero que se abrió.

Los perfiles se guardan en tu equipo, en `%APPDATA%\Brasa\perfiles.txt`.

### Ventilador y potencia

![Ajuste de potencia y ventilador](docs/ajuste.png)

En **Rendimiento → Ajuste** puedes cambiar:

| Ajuste | Qué hace |
| --- | --- |
| Límite de potencia | Cuánta energía puede gastar la gráfica, por encima o por debajo de lo normal |
| Curva del ventilador | A qué velocidad gira según la temperatura; los puntos se arrastran o se mueven con las flechas |
| Zero RPM | Si el ventilador se para cuando la gráfica está fría |

- Nada cambia hasta que pulsas **Aplicar** dos veces; antes ves la lista de cambios.
- Solo se aceptan valores que el driver permite, y el ventilador nunca baja al subir la temperatura.
- Después de aplicar, Brasa comprueba lo que ha quedado puesto. Si algo falla, lo deshace.
- **Valores de fábrica** quita todos los ajustes de la gráfica, también los hechos en Adrenalin.

El driver pide 5 °C entre los puntos de la curva. Si están más juntos, al mover uno
Brasa separa los demás hacia el lado frío. Los ajustes siguen puestos al cerrar
Brasa. Subir la potencia da más calor, ruido y consumo: hazlo poco a poco.

### Consultar la configuración

Brasa también muestra, sin poder cambiarlos todavía, la frecuencia y el voltaje, y
los datos de tu equipo. Hay un buscador para encontrar cualquier función.

### Dejarlo en segundo plano

Al cerrar la ventana, Brasa se queda junto al reloj y deja de consultar la
gráfica, salvo que haya un registro en marcha o se abra un juego con perfil. Para cerrarlo del todo, haz clic
derecho en la llama y elige **Salir**.

## Por qué es nativa

Muchos programas actuales son en realidad una página web con un navegador
completo dentro. Funcionan, pero ocupan más y gastan más memoria.

Una aplicación **nativa** es un programa que Windows ejecuta directamente, sin
navegador ni intermediarios. Por eso Brasa es un solo archivo, no se instala y se
puede dejar abierta sin que se note.

## Por qué está en Rust

Rust es un lenguaje de programación pensado para hacer programas rápidos y
difíciles de romper:

- **Es rápido.** Se convierte en código que el procesador ejecuta directamente.
- **Evita fallos típicos.** Antes de crear el programa, comprueba el uso de la
  memoria y rechaza errores que en otros lenguajes acaban en cierres inesperados.
  La excepción es la parte que habla con el driver de AMD: ahí Rust no puede
  comprobarlo todo, así que se mantiene pequeña y separada.
- **Permite repartir el trabajo con seguridad.** Una parte dibuja la ventana y
  otra habla con el driver. Si el driver tarda, la ventana sigue respondiendo.

## Medidas

Tomadas en un solo equipo (RX 6600, 1440p a 165 Hz); en el tuyo variarán.

| | Brasa |
| --- | --- |
| Tamaño | Un archivo de unos 5 MB |
| Memoria | Alrededor de 100 MB |
| Tiempo entre fotogramas al dibujar sin parar | 6 ms, el máximo del monitor |

Para repetir la última, define `BRASA_BENCH=1` y abre `brasa.exe` desde una consola.

## Qué falta

1. Cambiar frecuencia y voltaje.
2. Crear resoluciones personalizadas.
3. Grabar la pantalla y mostrar datos encima del juego.

Fallo conocido: en la RX 6600 el escalado por GPU se ha quedado encendido alguna vez
y el driver no dejaba apagarlo. Brasa lo comprueba y avisa. La causa no está clara; RSR
lo necesita, así que por ahora no se puede poner en los perfiles.

Sin probar todavía: el ventilador y la potencia con la gráfica a plena carga o
tras reiniciar el equipo, los FPS y los perfiles dentro de un juego real, los
interruptores de pantalla, cambiar la profundidad o el formato de color, borrar la caché de sombreadores,
equipos con varios monitores o varias gráficas y un reinicio del driver con
Brasa abierta.

## Cómo compilarla

Necesitas Windows, [Rust](https://rustup.rs), las herramientas de C++ de Visual
Studio y el driver de AMD.

```powershell
cargo build --release
```

El programa queda en `target\release\brasa.exe`. Si la ruta de la carpeta es muy
larga, define antes `CARGO_TARGET_DIR` con una corta.

Desde la consola también puedes usar:

```powershell
brasa.exe --probe
brasa.exe --set "Anti-Lag" on
brasa.exe --set Chill 60,120
```

El primero muestra todo lo que lee del driver; los otros cambian una función o su nivel.

Pruebas: `cargo test`. Las que necesitan una gráfica AMD se ejecutan con
`cargo test --release -- --ignored --test-threads=1`; algunas cambian
funciones y niveles un momento y los dejan como estaban, así que ejecútalas sin juegos abiertos.

## Cómo funciona por dentro

Brasa usa [ADLX](https://github.com/GPUOpen-LibrariesAndSDKs/ADLX), la vía
pública que AMD ofrece para que otros programas hablen con su driver. No contiene
código, logotipos ni imágenes de AMD Software.

| Archivo | Qué hace |
| --- | --- |
| `src/ui.rs` | Dibuja la ventana |
| `src/main.rs` | Arranque y conexión continua con el driver |
| `src/gpu.rs` | Lee métricas y cambia funciones |
| `src/window.rs` | Icono junto al reloj y ventana de Windows |
| `src/adlx/` | Conexión con ADLX; `sys.rs` se genera con `tools/gen_adlx.py` |

## Licencia

[MIT](LICENSE): puedes usar, copiar, modificar y compartir Brasa, incluso en
proyectos comerciales, si conservas el aviso de licencia. Se ofrece sin garantía.
Las definiciones de ADLX son de AMD y tienen su propia licencia MIT, en
`LICENSE-ADLX.txt`.

Proyecto independiente, sin relación con AMD. AMD y Radeon son marcas de Advanced
Micro Devices, Inc.

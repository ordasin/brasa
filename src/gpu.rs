//! La grafica: identidad, metricas y funciones, con sus interruptores y niveles.
use crate::adlx::{Adlx, Com, com, get, range, sys::*, text};

#[derive(Clone, Default)]
pub struct Info {
    pub name: String,
    pub vram_mb: u32,
    pub vram_type: String,
    pub software: String,
    pub driver: String,
    pub adlx: String,
    pub cpu: String,
    pub ram_mb: u32,
}

/// Un valor ajustable dentro de una funcion, con los limites que da el driver.
#[derive(Clone, Debug, PartialEq)]
pub struct Level {
    pub label: &'static str,
    pub unit: &'static str,
    pub value: i32,
    pub min: i32,
    pub max: i32,
    pub step: i32,
    /// Si no esta vacia, el valor se elige de esta lista en vez de con un deslizador.
    pub options: Choices,
}
pub type Choices = Vec<(i32, &'static str)>;

const VSYNC: &[(i32, &str)] = &[
    (WFVR_ALWAYS_OFF, "Siempre apagada"),
    (WFVR_OFF_UNLESS_APP_SPECIFIES, "Apagada salvo que lo pida el juego"),
    (WFVR_ON_UNLESS_APP_SPECIFIES, "Encendida salvo que lo pida el juego"),
    (WFVR_ALWAYS_ON, "Siempre encendida"),
];
const AA_MODES: &[(i32, &str)] = &[
    (AA_MODE_USE_APP_SETTINGS, "Usar ajustes del juego"),
    (AA_MODE_ENHANCE_APP_SETTINGS, "Mejorar ajustes del juego"),
    (AA_MODE_OVERRIDE_APP_SETTINGS, "Anular ajustes del juego"),
];
const AA_LEVELS: &[(i32, &str)] = &[
    (AA_LEVEL_2X, "2x"),
    (AA_LEVEL_2XEQ, "2xEQ"),
    (AA_LEVEL_4X, "4x"),
    (AA_LEVEL_4XEQ, "4xEQ"),
    (AA_LEVEL_8X, "8x"),
    (AA_LEVEL_8XEQ, "8xEQ"),
];
const AA_METHODS: &[(i32, &str)] = &[
    (AA_METHOD_MULTISAMPLING, "Muestreo múltiple"),
    (AA_METHOD_ADAPTIVE_MULTISAMPLING, "Muestreo múltiple adaptable"),
    (AA_METHOD_SUPERSAMPLING, "Supermuestreo"),
];
const AF_LEVELS: &[(i32, &str)] = &[(AF_LEVEL_X2, "2x"), (AF_LEVEL_X4, "4x"), (AF_LEVEL_X8, "8x"), (AF_LEVEL_X16, "16x")];
const T_MODES: &[(i32, &str)] = &[
    (T_MODE_AMD_OPTIMIZED, "Optimizada por AMD"),
    (T_MODE_USE_APP_SETTINGS, "Usar ajustes del juego"),
    (T_MODE_OVERRIDE_APP_SETTINGS, "Anular ajustes del juego"),
];
const T_LEVELS: &[(i32, &str)] = &[
    (T_LEVEL_OFF, "Apagada"),
    (T_LEVEL_2X, "2x"),
    (T_LEVEL_4X, "4x"),
    (T_LEVEL_6X, "6x"),
    (T_LEVEL_8X, "8x"),
    (T_LEVEL_16X, "16x"),
    (T_LEVEL_32X, "32x"),
    (T_LEVEL_64X, "64x"),
];
const SCALES: &[(i32, &str)] =
    &[(PRESERVE_ASPECT_RATIO, "Mantener proporción"), (FULL_PANEL, "Pantalla completa"), (CENTERED, "Centrado")];
const DEPTHS: &[(i32, &str)] =
    &[(BPC_6, "6 bpc"), (BPC_8, "8 bpc"), (BPC_10, "10 bpc"), (BPC_12, "12 bpc"), (BPC_14, "14 bpc"), (BPC_16, "16 bpc")];
const FORMATS: &[(i32, &str)] = &[
    (RGB_444_FULL, "RGB 4:4:4 completo"),
    (YCBCR_444, "YCbCr 4:4:4"),
    (YCBCR_422, "YCbCr 4:2:2"),
    (RGB_444_LIMITED, "RGB 4:4:4 limitado"),
    (YCBCR_420, "YCbCr 4:2:0"),
];
pub const CUSTOM_COLOR: &str = "Color personalizado";
pub const SHADER_CACHE: &str = "Borrar caché de sombreadores";

/// Lista de opciones. Con menos de dos no hay nada que elegir.
fn choice(label: &'static str, value: Option<i32>, options: Choices) -> Option<Level> {
    let value = value.filter(|_| options.len() > 1)?;
    Some(Level { label, unit: "", value, min: 0, max: 0, step: 1, options })
}
fn slider(label: &'static str, unit: &'static str, value: Option<i32>, r: Option<ADLX_IntRange>) -> Option<Level> {
    let (value, r) = (value?, r?);
    // Un rango vacio no deja nada que elegir.
    let (min, max, step) = (r.minValue, r.maxValue, r.step.max(1));
    (max > min).then_some(Level { label, unit, value, min, max, step, options: vec![] })
}
fn done(r: i32) -> Result<(), String> {
    // 1 significa que ya estaba en ese estado.
    if r == 0 || r == 1 { Ok(()) } else { Err(format!("El driver rechazó el cambio (error {r})")) }
}
impl Level {
    pub fn accepts(&self, v: i32) -> bool {
        if self.options.is_empty() { (self.min..=self.max).contains(&v) } else { self.options.iter().any(|o| o.0 == v) }
    }
    /// El valor permitido mas cercano.
    pub fn snap(&self, v: i32) -> i32 {
        let step = self.step.max(1);
        let near = self.min + (v.clamp(self.min, self.max) - self.min + step / 2) / step * step;
        if near > self.max { near - step } else { near }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Change {
    On(bool),
    /// Posicion del nivel dentro de la funcion y valor nuevo.
    Level(usize, i32),
    /// Accion sin estado, como borrar la cache.
    Run,
}

/// Una funcion de Adrenalin tal y como la ve el driver en este equipo.
#[derive(Clone)]
pub struct Feature {
    pub group: String,
    pub name: &'static str,
    pub supported: bool,
    /// `None` cuando la funcion no es un interruptor.
    pub enabled: Option<bool>,
    pub detail: String,
    pub levels: Vec<Level>,
}

impl Feature {
    /// Anticipa en pantalla un cambio que se acaba de pedir.
    pub fn apply(&mut self, change: Change) {
        match change {
            Change::On(on) => self.enabled = Some(on),
            Change::Run => {}
            Change::Level(i, v) => {
                let pushes = self.name == "Chill";
                for (k, l) in self.levels.iter_mut().enumerate() {
                    // En Chill el minimo y el maximo se empujan para no cruzarse.
                    if k == i || pushes && ((k > i && l.value < v) || (k < i && l.value > v)) {
                        l.value = v;
                    }
                }
            }
        }
    }
    /// Un nivel solo cuenta con la funcion encendida o en el modo que lo usa.
    pub fn shows(&self, i: usize) -> bool {
        let mode = self.levels.first().map(|l| l.value);
        match (self.enabled, self.name) {
            (Some(on), _) => on && self.writable(),
            (_, "Antialiasing") => i == 0 || mode == Some(AA_MODE_OVERRIDE_APP_SETTINGS) || i == 1 && mode == Some(AA_MODE_ENHANCE_APP_SETTINGS),
            (_, "Teselación") => i == 0 || mode == Some(T_MODE_OVERRIDE_APP_SETTINGS),
            _ => self.supported,
        }
    }
    /// Tiene un interruptor que se puede cambiar.
    pub fn writable(&self) -> bool {
        let graphics = self.group == "Gráficos";
        let display = self.group.starts_with("Pantalla") && !matches!(self.name, "HDCP" | "Vari-Bright");
        self.supported && self.enabled.is_some() && (graphics || display)
    }
    /// Se maneja con una lista en su propia fila; los demas niveles van debajo.
    pub fn main_choice(&self) -> Option<&Level> {
        self.levels.first().filter(|l| self.supported && self.enabled.is_none() && !l.options.is_empty())
    }
    pub fn status(&self) -> &'static str {
        match (self.supported, self.enabled) {
            (false, _) => "No disponible",
            (_, Some(true)) => "Activado",
            (_, Some(false)) => "Desactivado",
            _ => "Disponible",
        }
    }
}

#[derive(Clone, Copy, Default, Debug)]
pub struct Metrics {
    pub usage: Option<f64>,
    pub clock: Option<i32>,
    pub vram_clock: Option<i32>,
    pub temp: Option<f64>,
    pub hotspot: Option<f64>,
    pub mem_temp: Option<f64>,
    pub power: Option<f64>,
    pub fan: Option<i32>,
    pub vram_used: Option<i32>,
    pub voltage: Option<i32>,
    pub cpu: Option<f64>,
    pub ram_mb: Option<i32>,
    pub fps: Option<i32>,
}

pub const CSV_HEADER: &str = "epoch_ms;uso_gpu;mhz_gpu;mhz_vram;temp;punto_caliente;vatios;rpm;vram_mb;mv;uso_cpu;ram_mb;fps";

impl Metrics {
    /// La grafica no dio ningun dato.
    pub fn is_empty(&self) -> bool {
        self.usage.is_none() && self.clock.is_none() && self.temp.is_none() && self.power.is_none()
    }
    pub fn write_csv(&self, out: &mut impl std::io::Write) -> std::io::Result<()> {
        let ms = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis());
        // Una sola escritura por fila: un corte no deja lineas a medias.
        let mut row = format!("{ms}");
        let i = |v: Option<i32>| v.map(f64::from);
        // Una celda vacia significa que el driver no dio el dato.
        for v in [
            self.usage, i(self.clock), i(self.vram_clock), self.temp, self.hotspot, self.power, i(self.fan),
            i(self.vram_used), i(self.voltage), self.cpu, i(self.ram_mb), i(self.fps),
        ] {
            match v {
                Some(v) => row += &format!(";{v:.1}"),
                None => row.push(';'),
            }
        }
        row.push('\n');
        out.write_all(row.as_bytes())
    }
}

// El orden importa: los campos se liberan de arriba abajo y `adlx` debe ser el ultimo.
pub struct Gpu {
    perf: Com<IADLXPerformanceMonitoringServices>,
    gpu: Com<IADLXGPU>,
    adlx: Adlx,
}

impl Gpu {
    pub fn open() -> Result<Self, String> {
        let adlx = Adlx::new()?;
        let list = com!(adlx, GetGPUs).ok_or("El driver no devuelve la lista de graficas")?;
        let p = list.raw();
        // SAFETY: `p` esta viva; Size no tiene mas requisitos.
        let n = unsafe { ((*(*p).vt).Size)(p) };
        let gpus: Vec<_> = (0..n).filter_map(|i| com!(list, At_GPUList, i)).collect();
        // Con varias graficas se prefiere la que tiene mas memoria (la dedicada).
        let gpu = gpus
            .into_iter()
            .max_by_key(|g| get!(g, TotalVRAM).unwrap_or(0u32))
            .ok_or("No hay ninguna grafica AMD activa")?;
        let perf = com!(adlx, GetPerformanceMonitoringServices).ok_or("El driver no ofrece metricas")?;
        Ok(Self { perf, gpu, adlx })
    }

    pub fn info(&self) -> Info {
        let g2 = self.gpu.cast::<IADLXGPU2>();
        Info {
            name: text!(self.gpu, Name).unwrap_or_default(),
            vram_mb: get!(self.gpu, TotalVRAM).unwrap_or(0),
            vram_type: text!(self.gpu, VRAMType).unwrap_or_default(),
            software: g2.as_ref().and_then(|g| text!(g, AMDSoftwareVersion)).unwrap_or_default(),
            driver: g2.as_ref().and_then(|g| text!(g, DriverVersion)).unwrap_or_default(),
            adlx: self.adlx.version.clone(),
            cpu: crate::window::cpu_name(),
            ram_mb: get!(self.adlx, TotalSystemRAM).unwrap_or(0),
        }
    }

    pub fn metrics(&self) -> Metrics {
        let mut m = Metrics::default();
        if let Some(g) = com!(self.perf, GetCurrentGPUMetrics, self.gpu.raw()) {
            m.usage = get!(g, GPUUsage);
            m.clock = get!(g, GPUClockSpeed);
            m.vram_clock = get!(g, GPUVRAMClockSpeed);
            m.temp = get!(g, GPUTemperature);
            m.hotspot = get!(g, GPUHotspotTemperature);
            m.power = get!(g, GPUTotalBoardPower).or_else(|| get!(g, GPUPower));
            m.fan = get!(g, GPUFanSpeed);
            m.vram_used = get!(g, GPUVRAM);
            m.voltage = get!(g, GPUVoltage);
            m.mem_temp = g.cast::<IADLXGPUMetrics1>().and_then(|g| get!(g, GPUMemoryTemperature));
        }
        if let Some(s) = com!(self.perf, GetCurrentSystemMetrics) {
            m.cpu = get!(s, CPUUsage);
            m.ram_mb = get!(s, SystemRAM);
        }
        m.fps = com!(self.perf, GetCurrentFPS).and_then(|f| get!(f, FPS));
        m
    }

    /// Unica via de escritura: enciende, apaga o cambia el nivel de una funcion.
    pub fn set(&self, group: &str, name: &str, change: Change) -> Result<(), String> {
        if group.starts_with("Pantalla") {
            return self.set_display(group, name, change);
        }
        let on = match change {
            Change::On(on) => on,
            Change::Level(i, v) => return self.set_level(name, i, v),
            Change::Run if name == SHADER_CACHE => return self.clear_shader_cache(),
            Change::Run => return Err(format!("«{name}» no es una acción")),
        };
        let s = com!(self.adlx, Get3DSettingsServices).ok_or("El driver no ofrece ajustes gráficos")?;
        let g = self.gpu.raw();
        macro_rules! put {
            ($x:expr) => {{
                let x = $x.ok_or("El driver no ofrece esta función")?;
                if get!(x, IsSupported) != Some(true) {
                    return Err("Esta gráfica no admite la función".into());
                }
                let p = x.raw();
                // SAFETY: `p` esta viva y la firma viene de las cabeceras oficiales.
                unsafe { ((*(*p).vt).SetEnabled)(p, on) }
            }};
        }
        let r = match name {
            "Anti-Lag" => put!(com!(s, GetAntiLag, g)),
            "Chill" => put!(com!(s, GetChill, g)),
            "Boost" => put!(com!(s, GetBoost, g)),
            "Nitidez de imagen (RIS)" => put!(com!(s, GetImageSharpening, g)),
            "Super Resolution (RSR)" => put!(com!(s, GetRadeonSuperResolution)),
            "Fluid Motion Frames (AFMF)" => {
                put!(s.cast::<IADLX3DSettingsServices1>().and_then(|s| com!(s, GetAMDFluidMotionFrames)))
            }
            "Enhanced Sync" => put!(com!(s, GetEnhancedSync, g)),
            "Límite de FPS (FRTC)" => put!(com!(s, GetFrameRateTargetControl, g)),
            "Antialiasing morfológico" => put!(com!(s, GetMorphologicalAntiAliasing, g)),
            "Filtrado anisótropo" => put!(com!(s, GetAnisotropicFiltering, g)),
            "FSR forzado por el driver" => {
                put!(s.cast::<IADLX3DSettingsServices3>().and_then(|s| com!(s, GetFidelityFXSuperResolution, g)))
            }
            _ => return Err(format!("«{name}» no se puede cambiar todavía")),
        };
        done(r)
    }

    fn clear_shader_cache(&self) -> Result<(), String> {
        let s = com!(self.adlx, Get3DSettingsServices).ok_or("El driver no ofrece ajustes gráficos")?;
        let x = com!(s, GetResetShaderCache, self.gpu.raw()).ok_or("El driver no ofrece esta función")?;
        let p = x.raw();
        // SAFETY: `p` esta viva y la firma viene de las cabeceras oficiales.
        done(unsafe { ((*(*p).vt).ResetShaderCache)(p) })
    }

    fn set_level(&self, name: &str, i: usize, v: i32) -> Result<(), String> {
        let s = com!(self.adlx, Get3DSettingsServices).ok_or("El driver no ofrece ajustes gráficos")?;
        let g = self.gpu.raw();
        let missing = "El driver no ofrece esta función";
        macro_rules! put {
            ($x:expr, $range:ident, $set:ident) => {{
                let x = $x.ok_or(missing)?;
                let r = range!(x, $range).ok_or("El driver no indica los límites")?;
                if !(r.minValue..=r.maxValue).contains(&v) {
                    return Err(format!("El valor debe estar entre {} y {}", r.minValue, r.maxValue));
                }
                let p = x.raw();
                // SAFETY: `p` esta viva y la firma viene de las cabeceras oficiales.
                unsafe { ((*(*p).vt).$set)(p, v) }
            }};
        }
        macro_rules! pick {
            ($x:expr, $set:ident, $list:expr) => {{
                let x = $x.ok_or(missing)?;
                if !$list.iter().any(|o| o.0 == v) {
                    return Err("Ese valor no existe".into());
                }
                let p = x.raw();
                // SAFETY: igual que en `put!`.
                unsafe { ((*(*p).vt).$set)(p, v) }
            }};
        }
        let r = match (name, i) {
            ("Sincronización vertical", 0) => pick!(com!(s, GetWaitForVerticalRefresh, g), SetMode, VSYNC),
            ("Antialiasing", 0) => pick!(com!(s, GetAntiAliasing, g), SetMode, AA_MODES),
            ("Antialiasing", 1) => pick!(com!(s, GetAntiAliasing, g), SetLevel, AA_LEVELS),
            ("Antialiasing", 2) => pick!(com!(s, GetAntiAliasing, g), SetMethod, AA_METHODS),
            ("Filtrado anisótropo", 0) => pick!(com!(s, GetAnisotropicFiltering, g), SetLevel, AF_LEVELS),
            ("Teselación", 0) => pick!(com!(s, GetTessellation, g), SetMode, T_MODES),
            ("Teselación", 1) => pick!(com!(s, GetTessellation, g), SetLevel, T_LEVELS),
            ("Chill", 0 | 1) => {
                let x = com!(s, GetChill, g).ok_or(missing)?;
                let other: i32 = if i == 0 { get!(x, GetMaxFPS) } else { get!(x, GetMinFPS) }.unwrap_or(v);
                // Primero se aparta el otro extremo; el driver no admite un minimo mayor que el maximo.
                let crossed = if i == 0 { v > other } else { v < other };
                let low = || Ok::<_, String>(put!(Some(x.cast::<IADLX3DChill>().ok_or(missing)?), GetFPSRange, SetMinFPS));
                let high = || Ok::<_, String>(put!(Some(x.cast::<IADLX3DChill>().ok_or(missing)?), GetFPSRange, SetMaxFPS));
                if crossed {
                    let r = if i == 0 { high()? } else { low()? };
                    if r > 1 {
                        return Err(format!("El driver rechazó el cambio (error {r})"));
                    }
                }
                if i == 0 { low()? } else { high()? }
            }
            ("Boost", 0) => put!(com!(s, GetBoost, g), GetResolutionRange, SetResolution),
            ("Nitidez de imagen (RIS)", 0) => put!(com!(s, GetImageSharpening, g), GetSharpnessRange, SetSharpness),
            ("Super Resolution (RSR)", 0) => put!(com!(s, GetRadeonSuperResolution), GetSharpnessRange, SetSharpness),
            ("Límite de FPS (FRTC)", 0) => put!(com!(s, GetFrameRateTargetControl, g), GetFPSRange, SetFPS),
            _ => return Err(format!("«{name}» no tiene ese nivel")),
        };
        done(r)
    }

    /// Devuelve el color a los valores neutros, los que no modifican la imagen.
    fn reset_color(&self, group: &str) -> Result<(), String> {
        let mut now = vec![];
        self.displays(&mut now);
        let f = now.iter().find(|f| f.group == group && f.name == CUSTOM_COLOR).ok_or("Esa pantalla ya no está conectada")?;
        for (i, l) in f.levels.iter().enumerate() {
            let neutral = match l.label {
                "Temperatura" => 6500,
                "Brillo" | "Tono" => 0,
                _ => 100,
            };
            if l.value != neutral {
                self.set_display(group, CUSTOM_COLOR, Change::Level(i, neutral))?;
            }
        }
        Ok(())
    }

    fn set_display(&self, group: &str, name: &str, change: Change) -> Result<(), String> {
        let s = com!(self.adlx, GetDisplaysServices).ok_or("El driver no ofrece ajustes de pantalla")?;
        let list = com!(s, GetDisplays).ok_or("El driver no devuelve las pantallas")?;
        let p = list.raw();
        // SAFETY: `p` esta viva.
        let n = unsafe { ((*(*p).vt).Size)(p) };
        let d = (0..n)
            .filter_map(|i| com!(list, At_DisplayList, i).map(|d| (i, d)))
            .find(|(i, d)| display_group(*i, d) == group)
            .ok_or("Esa pantalla ya no está conectada")?
            .1;
        let missing = "El driver no ofrece esta función";
        let on = match change {
            Change::On(on) => on,
            Change::Run if name == CUSTOM_COLOR => return self.reset_color(group),
            Change::Run => return Err(format!("«{name}» no es una acción")),
            Change::Level(i, v) => {
                // Se comprueba con lo que el driver ofrece ahora: un formato no admitido dejaria la pantalla en negro.
                let mut now = vec![];
                self.displays(&mut now);
                let f = now.iter().find(|f| f.group == group && f.name == name && f.supported);
                let l = f.and_then(|f| f.levels.get(i)).ok_or(missing)?;
                if !l.accepts(v) {
                    return Err("Esta pantalla no admite ese valor".into());
                }
                macro_rules! level {
                    ($m:ident, $set:ident) => {{
                        let x = com!(s, $m, d.raw()).ok_or(missing)?;
                        let p = x.raw();
                        // SAFETY: `p` esta viva y la firma viene de las cabeceras oficiales.
                        unsafe { ((*(*p).vt).$set)(p, v) }
                    }};
                }
                return done(match (name, l.label) {
                    ("Modo de escalado", _) => level!(GetScalingMode, SetMode),
                    ("Profundidad de color", _) => level!(GetColorDepth, SetValue),
                    ("Formato de píxel", _) => level!(GetPixelFormat, SetValue),
                    (_, "Brillo") => level!(GetCustomColor, SetBrightness),
                    (_, "Contraste") => level!(GetCustomColor, SetContrast),
                    (_, "Saturación") => level!(GetCustomColor, SetSaturation),
                    (_, "Tono") => level!(GetCustomColor, SetHue),
                    (_, "Temperatura") => level!(GetCustomColor, SetTemperature),
                    _ => return Err(missing.into()),
                });
            }
        };
        macro_rules! put {
            ($m:ident) => {{
                let x = com!(s, $m, d.raw()).ok_or("El driver no ofrece esta función")?;
                if get!(x, IsSupported) != Some(true) {
                    return Err("Esta pantalla no admite la función".into());
                }
                let p = x.raw();
                // SAFETY: `p` esta viva y la firma viene de las cabeceras oficiales.
                unsafe { ((*(*p).vt).SetEnabled)(p, on) }
            }};
        }
        let r = match name {
            "FreeSync" => put!(GetFreeSync),
            "Superresolución virtual (VSR)" => put!(GetVirtualSuperResolution),
            "Escalado por GPU" => put!(GetGPUScaling),
            "Escalado por enteros" => put!(GetIntegerScaling),
            _ => return Err(format!("«{name}» no se puede cambiar todavía")),
        };
        done(r)
    }

    pub fn features(&self) -> Vec<Feature> {
        let mut out = Vec::new();
        self.graphics(&mut out);
        self.video(&mut out);
        self.displays(&mut out);
        self.tuning(&mut out);
        out
    }

    pub fn graphics_only(&self) -> Vec<Feature> {
        let mut out = Vec::new();
        self.graphics(&mut out);
        out
    }

    fn graphics(&self, out: &mut Vec<Feature>) {
        let Some(s) = com!(self.adlx, Get3DSettingsServices) else { return };
        let g = self.gpu.raw();
        let mut add = |name, supported: Option<bool>, enabled: Option<bool>, detail: String| {
            out.push(Feature { group: "Gráficos".into(), name, supported: supported == Some(true), enabled, detail, levels: vec![] })
        };
        macro_rules! toggle {
            ($name:literal, $x:expr, |$v:ident| $d:expr) => {
                match $x {
                    Some($v) => add($name, get!($v, IsSupported), get!($v, IsEnabled), $d),
                    None => add($name, None, None, String::new()),
                }
            };
        }
        let val = |label: &str, v: Option<i32>, unit: &str| v.map(|v| format!("{label} {v}{unit}")).unwrap_or_default();
        toggle!("Anti-Lag", com!(s, GetAntiLag, g), |_x| String::new());
        toggle!("Chill", com!(s, GetChill, g), |x| match (get!(x, GetMinFPS), get!(x, GetMaxFPS)) {
            (Some::<i32>(a), Some::<i32>(b)) => format!("{a}-{b} FPS"),
            _ => String::new(),
        });
        toggle!("Boost", com!(s, GetBoost, g), |x| val("Resolución mínima", get!(x, GetResolution), " %"));
        toggle!("Nitidez de imagen (RIS)", com!(s, GetImageSharpening, g), |x| val("Intensidad", get!(x, GetSharpness), " %"));
        toggle!("Super Resolution (RSR)", com!(s, GetRadeonSuperResolution), |x| val("Nitidez", get!(x, GetSharpness), " %"));
        toggle!(
            "Fluid Motion Frames (AFMF)",
            s.cast::<IADLX3DSettingsServices1>().and_then(|s| com!(s, GetAMDFluidMotionFrames)),
            |_x| String::new()
        );
        toggle!("Enhanced Sync", com!(s, GetEnhancedSync, g), |_x| String::new());
        toggle!("Límite de FPS (FRTC)", com!(s, GetFrameRateTargetControl, g), |x| val("", get!(x, GetFPS), " FPS").trim().into());
        if let Some(x) = com!(s, GetWaitForVerticalRefresh, g) {
            add("Sincronización vertical", get!(x, IsSupported), None, String::new());
        }
        if let Some(x) = com!(s, GetAntiAliasing, g) {
            add("Antialiasing", get!(x, IsSupported), None, String::new());
        }
        toggle!("Antialiasing morfológico", com!(s, GetMorphologicalAntiAliasing, g), |_x| String::new());
        toggle!("Filtrado anisótropo", com!(s, GetAnisotropicFiltering, g), |_x| String::new());
        if let Some(x) = com!(s, GetTessellation, g) {
            add("Teselación", get!(x, IsSupported), None, String::new());
        }
        if let Some(x) = com!(s, GetResetShaderCache, g) {
            add(SHADER_CACHE, get!(x, IsSupported), None, String::new());
        }
        let s3 = s.cast::<IADLX3DSettingsServices3>();
        toggle!(
            "Nitidez en el escritorio",
            s.cast::<IADLX3DSettingsServices2>().and_then(|s| com!(s, GetImageSharpenDesktop, g)),
            |_x| String::new()
        );
        toggle!(
            "FSR forzado por el driver",
            s3.as_ref().and_then(|s| com!(s, GetFidelityFXSuperResolution, g)),
            |_x| String::new()
        );
        for f in out.iter_mut().filter(|f| f.group == "Gráficos" && f.supported) {
            f.levels = match f.name {
                "Chill" => com!(s, GetChill, g).map_or(vec![], |x| {
                    vec![
                        slider("FPS mínimos", "FPS", get!(x, GetMinFPS), range!(x, GetFPSRange)),
                        slider("FPS máximos", "FPS", get!(x, GetMaxFPS), range!(x, GetFPSRange)),
                    ]
                }),
                "Boost" => com!(s, GetBoost, g)
                    .map_or(vec![], |x| vec![slider("Resolución mínima", "%", get!(x, GetResolution), range!(x, GetResolutionRange))]),
                "Nitidez de imagen (RIS)" => com!(s, GetImageSharpening, g)
                    .map_or(vec![], |x| vec![slider("Intensidad", "%", get!(x, GetSharpness), range!(x, GetSharpnessRange))]),
                "Super Resolution (RSR)" => com!(s, GetRadeonSuperResolution)
                    .map_or(vec![], |x| vec![slider("Nitidez", "%", get!(x, GetSharpness), range!(x, GetSharpnessRange))]),
                "Límite de FPS (FRTC)" => com!(s, GetFrameRateTargetControl, g)
                    .map_or(vec![], |x| vec![slider("FPS máximos", "FPS", get!(x, GetFPS), range!(x, GetFPSRange))]),
                "Sincronización vertical" => com!(s, GetWaitForVerticalRefresh, g)
                    .map_or(vec![], |x| vec![choice("Modo", get!(x, GetMode), VSYNC.to_vec())]),
                "Antialiasing" => com!(s, GetAntiAliasing, g).map_or(vec![], |x| {
                    vec![
                        choice("Modo", get!(x, GetMode), AA_MODES.to_vec()),
                        choice("Nivel", get!(x, GetLevel), AA_LEVELS.to_vec()),
                        choice("Método", get!(x, GetMethod), AA_METHODS.to_vec()),
                    ]
                }),
                "Filtrado anisótropo" => com!(s, GetAnisotropicFiltering, g)
                    .map_or(vec![], |x| vec![choice("Nivel", get!(x, GetLevel), AF_LEVELS.to_vec())]),
                "Teselación" => com!(s, GetTessellation, g).map_or(vec![], |x| {
                    vec![
                        choice("Modo", get!(x, GetMode), T_MODES.to_vec()),
                        choice("Nivel máximo", get!(x, GetLevel), T_LEVELS.to_vec()),
                    ]
                }),
                _ => vec![],
            }
            .into_iter()
            .flatten()
            .collect();
        }
    }

    fn video(&self, out: &mut Vec<Feature>) {
        let m = self.adlx.cast::<IADLXSystem2>().and_then(|s| com!(s, GetMultimediaServices));
        let g = self.gpu.raw();
        let mut add = |name, supported: Option<bool>, enabled| {
            out.push(Feature { group: "Vídeo".into(), name, supported: supported == Some(true), enabled, detail: String::new(), levels: vec![] })
        };
        match m.as_ref().and_then(|m| com!(m, GetVideoUpscale, g)) {
            Some(x) => add("Escalado de vídeo", get!(x, IsSupported), get!(x, IsEnabled)),
            None => add("Escalado de vídeo", None, None),
        }
        match m.as_ref().and_then(|m| com!(m, GetVideoSuperResolution, g)) {
            Some(x) => add("Superresolución de vídeo", get!(x, IsSupported), get!(x, IsEnabled)),
            None => add("Superresolución de vídeo", None, None),
        }
    }

    fn displays(&self, out: &mut Vec<Feature>) {
        let Some(s) = com!(self.adlx, GetDisplaysServices) else { return };
        let Some(list) = com!(s, GetDisplays) else { return };
        let p = list.raw();
        // SAFETY: `p` esta viva.
        let n = unsafe { ((*(*p).vt).Size)(p) };
        for i in 0..n {
            let Some(d) = com!(list, At_DisplayList, i) else { continue };
            let r = d.raw();
            let group = display_group(i, &d);
            let mut add = |name, supported: Option<bool>, enabled, levels: Vec<Option<Level>>| {
                let levels = levels.into_iter().flatten().collect();
                out.push(Feature { group: group.clone(), name, supported: supported == Some(true), enabled, detail: String::new(), levels })
            };
            macro_rules! toggle {
                ($name:literal, $m:ident) => {
                    match com!(s, $m, r) {
                        Some(x) => add($name, get!(x, IsSupported), get!(x, IsEnabled), vec![]),
                        None => add($name, None, None, vec![]),
                    }
                };
            }
            toggle!("FreeSync", GetFreeSync);
            toggle!("Superresolución virtual (VSR)", GetVirtualSuperResolution);
            toggle!("Escalado por GPU", GetGPUScaling);
            toggle!("Escalado por enteros", GetIntegerScaling);
            toggle!("HDCP", GetHDCP);
            toggle!("Vari-Bright", GetVariBright);
            if let Some(x) = com!(s, GetScalingMode, r) {
                add("Modo de escalado", get!(x, IsSupported), None, vec![choice("Modo", get!(x, GetMode), SCALES.to_vec())]);
            }
            // Solo se ofrece lo que admite este monitor.
            if let Some(x) = com!(s, GetColorDepth, r) {
                let list = DEPTHS.iter().filter(|o| get!(x, IsSupportedColorDepth, o.0) == Some(true)).copied().collect();
                add("Profundidad de color", get!(x, IsSupported), None, vec![choice("Valor", get!(x, GetValue), list)]);
            }
            if let Some(x) = com!(s, GetPixelFormat, r) {
                let list = FORMATS.iter().filter(|o| get!(x, IsSupportedPixelFormat, o.0) == Some(true)).copied().collect();
                add("Formato de píxel", get!(x, IsSupported), None, vec![choice("Valor", get!(x, GetValue), list)]);
            }
            if let Some(x) = com!(s, GetCustomColor, r) {
                macro_rules! color {
                    ($label:literal, $unit:literal, $ok:ident, $get:ident, $range:ident) => {
                        if get!(x, $ok) == Some(true) { slider($label, $unit, get!(x, $get), range!(x, $range)) } else { None }
                    };
                }
                let levels = vec![
                    color!("Temperatura", "K", IsTemperatureSupported, GetTemperature, GetTemperatureRange),
                    color!("Brillo", "", IsBrightnessSupported, GetBrightness, GetBrightnessRange),
                    color!("Tono", "", IsHueSupported, GetHue, GetHueRange),
                    color!("Contraste", "", IsContrastSupported, GetContrast, GetContrastRange),
                    color!("Saturación", "", IsSaturationSupported, GetSaturation, GetSaturationRange),
                ];
                add(CUSTOM_COLOR, Some(levels.iter().any(|l| l.is_some())), None, levels);
            }
            if let Some(x) = com!(s, GetCustomResolution, r) {
                add("Resoluciones personalizadas", get!(x, IsSupported), None, vec![]);
            }
        }
    }

    fn tuning(&self, out: &mut Vec<Feature>) {
        let Some(s) = com!(self.adlx, GetGPUTuningServices) else { return };
        let g = self.gpu.raw();
        let mut add = |name, supported: Option<bool>, enabled, detail: String| {
            out.push(Feature { group: "Ajuste de GPU".into(), name, supported: supported == Some(true), enabled, detail, levels: vec![] })
        };
        let span = |label: &str, now: Option<i32>, r: Option<ADLX_IntRange>, unit: &str| match (now, r) {
            (Some(n), Some(r)) => format!("{label} {n}{unit} (de {} a {})", r.minValue, r.maxValue),
            _ => String::new(),
        };
        let factory: Option<bool> = get!(s, IsAtFactory, g);
        add(
            "Valores de fábrica",
            Some(factory.is_some()),
            None,
            match factory {
                Some(true) => "Sin modificar".into(),
                Some(false) => "Modificados".into(),
                None => String::new(),
            },
        );
        add("Ajuste automático", get!(s, IsSupportedAutoTuning, g), None, String::new());
        add("Perfiles predefinidos", get!(s, IsSupportedPresetTuning, g), None, String::new());
        let d = com!(s, GetManualGFXTuning, g)
            .and_then(|x| x.cast::<IADLXManualGraphicsTuning2>())
            .map(|x| {
                format!(
                    "{}, {}",
                    span("máx.", get!(x, GetGPUMaxFrequency), range!(x, GetGPUMaxFrequencyRange), " MHz"),
                    span("voltaje", get!(x, GetGPUVoltage), range!(x, GetGPUVoltageRange), " mV")
                )
            });
        add("Frecuencia y voltaje", get!(s, IsSupportedManualGFXTuning, g), None, d.unwrap_or_default());
        let d = com!(s, GetManualVRAMTuning, g)
            .and_then(|x| x.cast::<IADLXManualVRAMTuning2>())
            .map(|x| span("máx.", get!(x, GetMaxVRAMFrequency), range!(x, GetMaxVRAMFrequencyRange), " MHz"));
        add("Memoria de vídeo", get!(s, IsSupportedManualVRAMTuning, g), None, d.unwrap_or_default());
        let d = com!(s, GetManualFanTuning, g).and_then(|x| x.cast::<IADLXManualFanTuning>()).map(|x| {
            match get!(x, GetZeroRPMState) {
                Some(true) => "Zero RPM activado",
                Some(false) => "Zero RPM desactivado",
                None => "",
            }
        });
        add("Curva de ventilador", get!(s, IsSupportedManualFanTuning, g), None, d.unwrap_or_default().into());
        let d = com!(s, GetManualPowerTuning, g)
            .and_then(|x| x.cast::<IADLXManualPowerTuning>())
            .map(|x| span("", get!(x, GetPowerLimit), range!(x, GetPowerLimitRange), " %"));
        add("Límite de potencia", get!(s, IsSupportedManualPowerTuning, g), None, d.unwrap_or_default().trim().into());
        match s.cast::<IADLXGPUTuningServices1>().and_then(|s| com!(s, GetSmartAccessMemory, g)) {
            Some(x) => add("Smart Access Memory", get!(x, IsSupported), get!(x, IsEnabled), String::new()),
            None => add("Smart Access Memory", None, None, String::new()),
        }
    }
}

fn display_group(i: u32, d: &Com<IADLXDisplay>) -> String {
    let r = d.raw();
    let (mut w, mut h) = (0, 0);
    // SAFETY: `r` esta viva y los dos destinos son enteros validos.
    unsafe { ((*(*r).vt).NativeResolution)(r, &mut w, &mut h) };
    let hz: f64 = get!(d, RefreshRate).unwrap_or(0.0);
    let name = text!(d, Name).filter(|n| !n.is_empty()).unwrap_or_else(|| "Pantalla".into());
    format!("Pantalla {}: {name} ({w}x{h}, {hz:.0} Hz)", i + 1)
}

/// Necesitan una grafica AMD: `cargo test --release -- --ignored --test-threads=1`.
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore]
    fn reopens_many_times() {
        for _ in 0..40 {
            let g = Gpu::open().unwrap();
            assert!(!g.metrics().is_empty());
        }
    }

    #[test]
    #[ignore]
    fn reads_steadily() {
        let g = Gpu::open().unwrap();
        let n = g.features().len();
        for _ in 0..5000 {
            assert!(!g.metrics().is_empty());
            assert_eq!(g.features().len(), n);
        }
    }

    #[test]
    fn levels_stay_valid() {
        let l = Level { label: "", unit: "", value: 10, min: 10, max: 95, step: 10, options: vec![] };
        assert_eq!([-5, 14, 15, 94, 999].map(|v| l.snap(v)), [10, 10, 20, 90, 90]);
        let two = vec![Level { value: 40, ..l.clone() }, Level { value: 60, ..l }];
        let mut f = Feature { group: String::new(), name: "Chill", supported: true, enabled: Some(true), detail: String::new(), levels: two };
        f.apply(Change::Level(0, 80));
        assert_eq!([f.levels[0].value, f.levels[1].value], [80, 80]);
        f.apply(Change::Level(1, 30));
        assert_eq!([f.levels[0].value, f.levels[1].value], [30, 30]);
    }

    /// Cambia de verdad cada nivel y lo deja todo como estaba.
    #[test]
    #[ignore]
    fn levels_reach_the_driver() {
        let g = Gpu::open().unwrap();
        let all = || g.features();
        let find = |f: &Feature| all().into_iter().find(|o| o.group == f.group && o.name == f.name).unwrap();
        let before = all();
        let mut problems = vec![];
        for f in before.iter().filter(|f| f.supported && (f.writable() || !f.levels.is_empty())) {
            let set = |c| g.set(&f.group, f.name, c);
            let screen = f.group.starts_with("Pantalla");
            // Cambiar formato o profundidad apaga la imagen un instante: solo se reescribe el valor actual.
            let blinks = matches!(f.name, "Profundidad de color" | "Formato de píxel");
            if f.levels.is_empty() {
                // Los interruptores de pantalla tambien la apagan; aqui solo los graficos.
                if !screen {
                    let want = f.enabled.map(|on| !on);
                    let done = set(Change::On(want.unwrap()));
                    let got = find(f).enabled;
                    println!("{}: pido {want:?}, leo {got:?}", f.name);
                    if done.is_err() || got != want {
                        problems.push(format!("{}: {done:?}, leido {got:?}", f.name));
                    }
                    let _ = set(Change::On(f.enabled.unwrap()));
                }
                continue;
            }
            // Se abre la funcion del todo para que aparezcan sus niveles.
            let opened = match f.main_choice() {
                Some(_) if screen => Ok(()),
                Some(l) => set(Change::Level(0, l.options.last().unwrap().0)),
                None if f.enabled.is_some() => set(Change::On(true)),
                None => Ok(()),
            };
            if let Err(e) = opened {
                problems.push(format!("{} abrir: {e}", f.name));
            }
            let full = find(f).levels;
            for (i, l) in full.iter().enumerate() {
                let near = if l.value < l.max { l.value + l.step } else { l.value - l.step };
                let wants: Vec<i32> = match (blinks, l.options.is_empty(), screen) {
                    (true, ..) => vec![l.value],
                    (_, true, true) => vec![near],
                    (_, true, false) => vec![l.min, l.max, l.snap((l.min + l.max) / 2)],
                    _ => l.options.iter().map(|o| o.0).collect(),
                };
                for want in wants {
                    let done = set(Change::Level(i, want));
                    let got = find(f).levels.get(i).map(|l| l.value);
                    println!("{} / {} [{}-{} paso {}, {} opciones]: pido {want}, leo {got:?}", f.name, l.label, l.min, l.max, l.step, l.options.len());
                    if done.is_err() || got != Some(want) {
                        problems.push(format!("{} / {} {want}: {done:?}, leido {got:?}", f.name, l.label));
                    }
                }
                if set(Change::Level(i, 99_999)).is_ok() {
                    problems.push(format!("{}: acepto un valor imposible", f.name));
                }
                let _ = set(Change::Level(i, l.value));
            }
            if f.name == CUSTOM_COLOR {
                for (i, l) in full.iter().enumerate() {
                    let _ = set(Change::Level(i, l.value + l.step));
                }
                let done = set(Change::Run);
                let now: Vec<i32> = find(f).levels.iter().map(|l| l.value).collect();
                println!("{} restablecer: {now:?}", f.name);
                if done.is_err() || now.iter().any(|v| ![0, 100, 6500].contains(v)) {
                    problems.push(format!("restablecer color: {done:?} {now:?}"));
                }
            }
            for (i, l) in full.iter().enumerate().rev() {
                let _ = set(Change::Level(i, l.value));
            }
            for (i, l) in f.levels.iter().enumerate().rev() {
                let _ = set(Change::Level(i, l.value));
            }
            if let Some(on) = f.enabled {
                let _ = set(Change::On(on));
            }
        }
        // Activar una funcion puede apagar otra incompatible.
        for f in before.iter().filter(|f| f.writable() && f.group == "Gráficos") {
            let _ = g.set(&f.group, f.name, Change::On(f.enabled == Some(true)));
        }
        for (a, b) in before.iter().zip(all()) {
            if (a.enabled, &a.levels) != (b.enabled, &b.levels) {
                problems.push(format!("sin restaurar {}: {:?} {:?} -> {:?} {:?}", a.name, a.enabled, a.levels, b.enabled, b.levels));
            }
        }
        assert!(problems.is_empty(), "{problems:#?}");
    }

    #[test]
    fn csv_rows_match_header() {
        let mut out = vec![];
        Metrics::default().write_csv(&mut out).unwrap();
        let row = String::from_utf8(out).unwrap();
        assert_eq!(row.trim_end().split(';').count(), CSV_HEADER.split(';').count());
    }
}

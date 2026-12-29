//! Perfiles por juego: guardar, aplicar al abrir el juego y devolver los ajustes al cerrarlo.
use crate::gpu::{Change, Feature, Gpu, Level};
use std::collections::BTreeMap;
use std::path::Path;

/// Ajuste (funcion, nivel) y su valor. El nivel vacio es el interruptor: 1 encendido, 0 apagado.
pub type Values = BTreeMap<(String, String), i32>;

/// No va en los perfiles: necesita el escalado por GPU, y el driver puede dejarlo encendido sin poder apagarlo.
/// Si el usuario la tenia puesta y otra funcion del perfil la apaga, si se le devuelve al cerrar el juego.
pub const NOT_IN_PROFILES: &str = "Super Resolution (RSR)";

/// Al encender una, el driver apaga la otra sin avisar. Medido en una RX 6600 con `finds_rivals`.
const RIVALS: [(&str, &str); 4] = [
    ("Anti-Lag", "Chill"),
    ("Chill", "Boost"),
    ("Boost", "Super Resolution (RSR)"),
    ("Nitidez de imagen (RIS)", "Super Resolution (RSR)"),
];
/// Apaga las que no pueden acompanar a `name`, para que el perfil muestre lo que de verdad se aplicara.
pub fn drop_rivals(features: &mut [Feature], name: &str) {
    for f in features {
        if RIVALS.contains(&(f.name, name)) || RIVALS.contains(&(name, f.name)) {
            f.enabled = f.enabled.map(|_| false);
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Profile {
    /// Ruta del ejecutable; identifica al perfil.
    pub path: String,
    pub values: Values,
}
impl Profile {
    pub fn name(&self) -> &str {
        name(&self.path)
    }
}
pub fn name(path: &str) -> &str {
    let file = path.rsplit(['\\', '/']).next().unwrap_or(path);
    file.rsplit_once('.').map_or(file, |f| f.0)
}

/// Un perfil en uso, con lo necesario para deshacerlo.
#[derive(Clone, Debug, PartialEq)]
pub struct Active {
    pub profile: Profile,
    /// Ajustes del usuario antes de abrir el juego.
    pub before: Values,
    /// Lo que quedo puesto al aplicar el perfil.
    pub applied: Values,
}

pub fn values(features: &[Feature]) -> Values {
    let mut out = Values::new();
    for f in features.iter().filter(|f| f.group == "Gráficos" && f.supported) {
        if let Some(on) = f.enabled {
            out.insert((f.name.into(), String::new()), on as i32);
        }
        for l in &f.levels {
            out.insert((f.name.into(), l.label.into()), l.value);
        }
    }
    out
}

/// Lo que se guarda en un perfil.
pub fn profile_values(features: &[Feature]) -> Values {
    let mut out = values(features);
    out.retain(|(f, _), _| f != NOT_IN_PROFILES);
    out
}

/// Las funciones de grafica con los valores de un perfil, para editarlo con los mismos controles.
pub fn overlay(features: &[Feature], values: &Values) -> Vec<Feature> {
    let ours = |f: &&Feature| f.group == "Gráficos" && f.name != NOT_IN_PROFILES && f.supported && (f.enabled.is_some() || !f.levels.is_empty());
    let mut out: Vec<Feature> = features.iter().filter(ours).cloned().collect();
    for f in &mut out {
        // Describe el estado real, no el del perfil.
        f.detail.clear();
        let get = |label: &str| values.get(&(f.name.to_owned(), label.to_owned())).copied();
        f.enabled = f.enabled.map(|on| get("").map_or(on, |v| v == 1));
        for l in &mut f.levels {
            l.value = get(l.label).filter(|v| l.accepts(*v)).unwrap_or(l.value);
        }
    }
    out
}

pub trait Driver {
    fn read(&self) -> Vec<Feature>;
    fn write(&self, name: &str, change: Change) -> Result<(), String>;
}
impl Driver for Gpu {
    fn read(&self) -> Vec<Feature> {
        self.graphics_only()
    }
    fn write(&self, name: &str, change: Change) -> Result<(), String> {
        self.set("Gráficos", name, change)
    }
}

/// Lleva el driver a esos valores tocando solo lo que difiere. Devuelve los fallos.
pub fn write(driver: &impl Driver, target: &Values) -> Vec<String> {
    let mut errors = vec![];
    // Primero lo que se apaga: algunas funciones no pueden estar encendidas a la vez.
    for off in [true, false] {
        for f in &driver.read() {
            let on = target.get(&(f.name.to_owned(), String::new())).copied();
            let differs = |(i, l): (usize, &Level)| f.shows(i) && target.get(&(f.name.to_owned(), l.label.to_owned())).is_some_and(|v| *v != l.value);
            let needed = on.is_some_and(|on| f.enabled != Some(on == 1)) || f.levels.iter().enumerate().any(differs);
            if (on == Some(0)) == off
                && needed
                && let Err(e) = write_one(driver, f.name, on, target)
            {
                errors.push(format!("{}: {e}", f.name));
            }
        }
    }
    errors
}

fn write_one(driver: &impl Driver, name: &'static str, on: Option<i32>, target: &Values) -> Result<(), String> {
    let read = || driver.read().into_iter().find(|f| f.name == name).ok_or("ya no está disponible");
    if on == Some(1) && read()?.enabled == Some(false) {
        driver.write(name, Change::On(true))?;
    }
    // Un modo puede mostrar u ocultar niveles, y Chill empuja el otro extremo: se repasa hasta que cuadre.
    for _ in 0..3 {
        let f = read()?;
        let main = f.main_choice().is_some();
        let mut pending: Vec<(usize, i32)> = (0..f.levels.len())
            .filter(|i| f.shows(*i))
            .filter_map(|i| {
                let l = &f.levels[i];
                let v = *target.get(&(name.to_owned(), l.label.to_owned()))?;
                (v != l.value && l.accepts(v)).then_some((i, v))
            })
            .collect();
        if pending.is_empty() {
            break;
        }
        if main {
            // El modo va al final: al cambiarlo podrian ocultarse niveles que aun hay que devolver.
            pending.sort_by_key(|p| p.0 == 0);
        }
        for (i, v) in pending {
            driver.write(name, Change::Level(i, v))?;
        }
    }
    if on == Some(0) && read()?.enabled == Some(true) {
        driver.write(name, Change::On(false))?;
    }
    Ok(())
}

pub fn apply(driver: &impl Driver, profile: &Profile, before: Values) -> (Active, Vec<String>) {
    let mut errors = write(driver, &profile.values);
    let applied = values(&driver.read());
    // Otra grafica puede tener incompatibilidades que aqui no se conocen.
    let refused = |((f, l), v): (&(String, String), &i32)| (l.is_empty() && *v == 1 && applied.get(&(f.clone(), l.clone())) == Some(&0)).then(|| f.clone());
    let refused: Vec<String> = profile.values.iter().filter_map(refused).collect();
    if errors.is_empty() && !refused.is_empty() {
        errors.push(format!("tu gráfica no permite {} junto al resto del perfil", refused.join(", ")));
    }
    (Active { profile: profile.clone(), before, applied }, errors)
}

/// Devuelve lo que cambio el perfil y respeta lo que se haya cambiado a mano despues.
pub fn restore(driver: &impl Driver, active: &Active) -> Vec<String> {
    let now = values(&driver.read());
    let target = active
        .before
        .iter()
        .filter(|(k, v)| active.applied.get(*k) != Some(*v) && now.get(*k) == active.applied.get(*k))
        .map(|(k, v)| (k.clone(), *v))
        .collect();
    write(driver, &target)
}

// Archivo de texto: `[ruta]` abre un perfil y cada linea es `funcion<TAB>nivel<TAB>valor`.
fn put(out: &mut String, title: &str, values: &Values) {
    *out += &format!("[{title}]\n");
    for ((f, l), v) in values {
        *out += &format!("{f}\t{l}\t{v}\n");
    }
}
fn sections(text: &str) -> Vec<(String, Values)> {
    let mut out: Vec<(String, Values)> = vec![];
    for line in text.trim_start_matches('\u{feff}').lines() {
        if let Some(title) = line.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
            out.push((title.into(), Values::new()));
        } else if let [f, l, v] = line.split('\t').collect::<Vec<_>>()[..]
            && let (Ok(v), Some(last)) = (v.trim().parse(), out.last_mut())
        {
            last.1.insert((f.into(), l.into()), v);
        }
    }
    out
}

fn read_file(path: &Path) -> std::io::Result<Option<String>> {
    match std::fs::read_to_string(path) {
        Ok(t) => Ok(Some(t)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e),
    }
}
/// Se escribe aparte y se renombra: un corte de luz no deja el archivo a medias.
fn write_file(path: &Path, text: &str) -> std::io::Result<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let part = path.with_extension("nuevo");
    let mut file = std::fs::File::create(&part)?;
    std::io::Write::write_all(&mut file, text.as_bytes())?;
    file.sync_all()?;
    drop(file);
    std::fs::rename(part, path)
}

pub fn load(dir: &Path) -> std::io::Result<Vec<Profile>> {
    let text = read_file(&dir.join("perfiles.txt"))?.unwrap_or_default();
    let profile = |(path, mut values): (String, Values)| {
        // Los perfiles de versiones anteriores si la incluian.
        values.retain(|(f, _), _| f != NOT_IN_PROFILES);
        Profile { path, values }
    };
    Ok(sections(&text).into_iter().map(profile).collect())
}
pub fn save(dir: &Path, profiles: &[Profile]) -> std::io::Result<()> {
    let mut text = String::new();
    for p in profiles {
        put(&mut text, &p.path, &p.values);
    }
    write_file(&dir.join("perfiles.txt"), &text)
}
pub fn load_active(dir: &Path) -> Option<Active> {
    let text = read_file(&dir.join("en-uso.txt")).ok()??;
    let mut s = sections(&text).into_iter();
    let ((path, values), (_, before), (_, applied)) = (s.next()?, s.next()?, s.next()?);
    Some(Active { profile: Profile { path, values }, before, applied })
}
pub fn save_active(dir: &Path, active: Option<&Active>) -> std::io::Result<()> {
    let path = dir.join("en-uso.txt");
    let Some(a) = active else {
        return match std::fs::remove_file(path) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e),
            _ => Ok(()),
        };
    };
    let mut text = String::new();
    put(&mut text, &a.profile.path, &a.profile.values);
    put(&mut text, "antes", &a.before);
    put(&mut text, "aplicado", &a.applied);
    write_file(&path, &text)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    /// Driver de mentira en el que Boost y Chill no pueden estar encendidos a la vez.
    struct Fake(RefCell<Vec<Feature>>, RefCell<usize>);
    impl Driver for Fake {
        fn read(&self) -> Vec<Feature> {
            self.0.borrow().clone()
        }
        fn write(&self, name: &str, change: Change) -> Result<(), String> {
            *self.1.borrow_mut() += 1;
            let mut all = self.0.borrow_mut();
            let rivals: &[&str] = match name {
                "Boost" => &["Chill", NOT_IN_PROFILES],
                "Chill" => &["Boost"],
                _ => &[],
            };
            if change == Change::On(true) {
                all.iter_mut().filter(|f| rivals.contains(&f.name)).for_each(|f| f.enabled = Some(false));
            }
            let f = all.iter_mut().find(|f| f.name == name).ok_or("no existe")?;
            if let Change::Level(i, v) = change
                && (!f.shows(i) || !f.levels[i].accepts(v))
            {
                return Err("nivel no válido".into());
            }
            f.apply(change);
            Ok(())
        }
    }
    fn level(label: &'static str, value: i32, options: Vec<(i32, &'static str)>) -> Level {
        Level { label, unit: "", value, min: 0, max: 300, step: 1, options }
    }
    fn fake() -> Fake {
        let f = |name, enabled, levels| Feature { group: "Gráficos".into(), name, supported: true, enabled, detail: String::new(), levels };
        let modes = vec![(0, "Juego"), (1, "Mejorar"), (2, "Anular")];
        Fake(
            RefCell::new(vec![
                f("Anti-Lag", Some(true), vec![]),
                f("Boost", Some(true), vec![level("Resolución mínima", 50, vec![])]),
                f("Chill", Some(false), vec![level("FPS mínimos", 30, vec![]), level("FPS máximos", 40, vec![])]),
                f("Antialiasing", None, vec![level("Modo", 0, modes), level("Nivel", 2, vec![(2, "2x"), (8, "8x")])]),
            ]),
            RefCell::new(0),
        )
    }
    /// Mide en la grafica que funciones apaga el driver al encender otra.
    #[test]
    #[ignore]
    fn finds_rivals() {
        let g = Gpu::open().unwrap();
        let start = std::time::Instant::now();
        let all = g.read();
        println!("una lectura: {:?}", start.elapsed());
        let before = values(&all);
        let rsr = g.may_test_rsr();
        let names: Vec<_> = all.iter().filter(|f| f.supported && f.writable() && (rsr || f.name != NOT_IN_PROFILES)).map(|f| f.name).collect();
        let on = |name: &str| g.read().iter().any(|f| f.name == name && f.enabled == Some(true));
        let set = |name: &str, v| drop(g.write(name, Change::On(v)));
        names.iter().for_each(|n| set(n, false));
        let mut found = vec![];
        for (i, a) in names.iter().enumerate() {
            for b in &names[i + 1..] {
                // Solo cuenta si pasa siempre: el driver da a veces una lectura suelta que no se repite.
                let clash = || {
                    set(a, true);
                    set(b, true);
                    let first = !on(a);
                    set(a, true);
                    let clash = first || !on(b);
                    set(a, false);
                    set(b, false);
                    clash
                };
                if clash() {
                    if clash() && clash() {
                        found.push((*a, *b));
                    } else {
                        println!("lectura suelta: {a} y {b}");
                    }
                }
            }
        }
        let start = std::time::Instant::now();
        let errors = write(&g, &before);
        println!("restaurar: {:?} {errors:?}\nrivales: {found:?}\ntotal {:?}", start.elapsed(), names);
        assert_eq!(values(&g.read()), before);
        let known: Vec<_> = RIVALS.into_iter().filter(|r| rsr || r.1 != NOT_IN_PROFILES).collect();
        assert_eq!(found, known);
    }

    #[test]
    fn warns_when_the_driver_refuses_a_pair() {
        let d = fake();
        let mut p = game(&d);
        p.values.insert(key("Boost", ""), 1);
        let (_, errors) = apply(&d, &p, values(&d.read()));
        assert!(errors.len() == 1 && errors[0].contains("no permite"), "{errors:?}");
    }

    fn key(f: &str, l: &str) -> (String, String) {
        (f.into(), l.into())
    }
    fn game(d: &Fake) -> Profile {
        let mut v = values(&d.read());
        for (f, l, n) in [
            ("Anti-Lag", "", 0), ("Boost", "", 0), ("Chill", "", 1), ("Chill", "FPS mínimos", 100),
            ("Chill", "FPS máximos", 120), ("Antialiasing", "Modo", 2), ("Antialiasing", "Nivel", 8),
        ] {
            v.insert(key(f, l), n);
        }
        Profile { path: r"C:\Juegos\Prueba.exe".into(), values: v }
    }

    #[test]
    fn applies_and_restores_everything() {
        let d = fake();
        let before = values(&d.read());
        let p = game(&d);
        let (a, errors) = apply(&d, &p, before.clone());
        assert_eq!((errors.len(), &a.applied), (0, &p.values));
        assert!(restore(&d, &a).is_empty());
        assert_eq!(values(&d.read()), before);
        // Aplicar lo que ya hay no escribe nada.
        let writes = *d.1.borrow();
        write(&d, &before);
        assert_eq!(*d.1.borrow(), writes);
    }

    #[test]
    fn keeps_what_the_user_changed_while_playing() {
        let d = fake();
        let before = values(&d.read());
        let (a, _) = apply(&d, &game(&d), before.clone());
        d.write("Anti-Lag", Change::On(true)).unwrap();
        d.write("Chill", Change::Level(1, 200)).unwrap();
        assert!(restore(&d, &a).is_empty());
        let mut want = before;
        want.insert(key("Chill", "FPS máximos"), 200);
        assert_eq!(values(&d.read()), want);
    }

    /// Un perfil antiguo con RSR no la toca, y si Boost la apaga, el usuario la recupera.
    #[test]
    fn rsr_stays_out_of_profiles() {
        let d = fake();
        d.write("Boost", Change::On(false)).unwrap();
        let rsr = Feature { group: "Gráficos".into(), name: NOT_IN_PROFILES, supported: true, enabled: Some(true), detail: String::new(), levels: vec![level("Nitidez", 75, vec![])] };
        d.0.borrow_mut().push(rsr);
        let before = values(&d.read());
        assert!(profile_values(&d.read()).keys().all(|k| k.0 != NOT_IN_PROFILES));
        assert!(overlay(&d.read(), &before).iter().all(|f| f.name != NOT_IN_PROFILES));
        let dir = std::env::temp_dir().join(format!("brasa-rsr-{}", std::process::id()));
        let mut old = Profile { path: r"C:\a.exe".into(), values: before.clone() };
        old.values.insert(key(NOT_IN_PROFILES, ""), 0);
        save(&dir, std::slice::from_ref(&old)).unwrap();
        let mut p = load(&dir).unwrap().remove(0);
        std::fs::remove_dir_all(&dir).unwrap();
        let (a, errors) = apply(&d, &p, before.clone());
        assert!(errors.is_empty() && values(&d.read()) == before, "un perfil sin cambios no toca nada");
        assert!(restore(&d, &a).is_empty());
        p.values.insert(key("Boost", ""), 1);
        let (a, errors) = apply(&d, &p, before.clone());
        assert!(errors.is_empty(), "{errors:?}");
        assert_eq!(values(&d.read())[&key(NOT_IN_PROFILES, "")], 0);
        assert!(restore(&d, &a).is_empty());
        assert_eq!(values(&d.read()), before);
    }

    #[test]
    fn files_survive_a_round_trip_and_damage() {
        let dir = std::env::temp_dir().join(format!("brasa-perfiles-{}", std::process::id()));
        let d = fake();
        let p = game(&d);
        assert_eq!(load(&dir).unwrap(), []);
        save(&dir, std::slice::from_ref(&p)).unwrap();
        assert_eq!(load(&dir).unwrap(), std::slice::from_ref(&p));
        let (a, _) = apply(&d, &p, values(&d.read()));
        save_active(&dir, Some(&a)).unwrap();
        assert_eq!(load_active(&dir), Some(a));
        save_active(&dir, None).unwrap();
        save_active(&dir, None).unwrap();
        assert_eq!(load_active(&dir), None);
        std::fs::write(dir.join("perfiles.txt"), "basura\n[C:\\a.exe]\nBoost\t\tx\nBoost\t\t1\nmal\n").unwrap();
        let read = load(&dir).unwrap();
        std::fs::remove_dir_all(&dir).unwrap();
        assert_eq!((read.len(), read[0].values.len(), read[0].name()), (1, 1, "a"));
    }
}

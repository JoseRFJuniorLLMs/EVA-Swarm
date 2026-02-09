//! Eldercare demo - simulates 10 elderly persons in Lisboa

use eva_swarm_common::{Location, ElderlyPerson, RiskLevel};
use rand::Rng;

/// Generate simulated elderly persons in Lisboa area
pub fn generate_elderly_persons(count: usize) -> Vec<ElderlyPerson> {
    let mut rng = rand::thread_rng();
    let mut persons = Vec::new();

    // Lisboa center coordinates
    const LISBOA_LAT: f64 = 38.7223;
    const LISBOA_LON: f64 = -9.1393;
    const SPREAD: f64 = 0.02; // ~2km radius

    let names = vec![
        "Maria Silva", "João Santos", "Ana Costa", "Manuel Oliveira",
        "Teresa Rodrigues", "António Ferreira", "Isabel Pereira",
        "Carlos Martins", "Fernanda Alves", "José Ribeiro",
    ];

    for i in 0..count {
        let lat = LISBOA_LAT + rng.gen_range(-SPREAD..SPREAD);
        let lon = LISBOA_LON + rng.gen_range(-SPREAD..SPREAD);
        let location = Location::new(lat, lon);

        let risk_value = rng.gen::<f64>();
        let risk_level = RiskLevel::from(risk_value);

        let age = rng.gen_range(65..95);

        let name = if i < names.len() {
            names[i].to_string()
        } else {
            format!("Elder {}", i)
        };

        persons.push(ElderlyPerson::new(
            i as u32,
            name,
            location,
            risk_level,
            age,
        ));
    }

    persons
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_generate_elderly_persons() {
        let persons = generate_elderly_persons(10);
        assert_eq!(persons.len(), 10);

        // Verify all persons have unique IDs
        let mut ids: Vec<_> = persons.iter().map(|p| p.id).collect();
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), 10);

        // Verify all persons are in Lisboa area
        for person in &persons {
            assert!(person.location.latitude > 38.7 && person.location.latitude < 38.75);
            assert!(person.location.longitude > -9.16 && person.location.longitude < -9.12);
        }
    }
}

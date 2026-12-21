use randomdex_core::{
    filter_creatures, search_creatures, Blueprint, BlueprintTemplate, Creature, Franchise,
    FranchiseDetails, RollFilter, SeededRoller,
};
use std::collections::{HashMap, HashSet};

fn sample_creatures() -> Vec<Creature> {
    vec![
        Creature {
            id: "pkmn:25".into(),
            franchise: Franchise::Pokemon,
            name: "Pikachu".into(),
            alt_name: Some("pikachu".into()),
            dex_number: Some("#0025".into()),
            image: "https://example.com/pika.png".into(),
            secondary_image: None,
            tags: vec!["Eléctrico".into()],
            gallery: vec![],
            details: FranchiseDetails::Pokemon {
                national_id: 25,
                generation: 1,
                is_alt_form: false,
                abilities: vec!["Electricidad Estática".into()],
                stats: [35, 55, 40, 50, 50, 90],
                evolutions: vec![],
            },
        },
        Creature {
            id: "pkmn:10035".into(),
            franchise: Franchise::Pokemon,
            name: "Charizard".into(),
            alt_name: Some("charizard-mega-y".into()),
            dex_number: Some("#0006".into()),
            image: "https://example.com/zard.png".into(),
            secondary_image: None,
            tags: vec!["Fuego".into(), "Volador".into()],
            gallery: vec![],
            details: FranchiseDetails::Pokemon {
                national_id: 6,
                generation: 1,
                is_alt_form: true,
                abilities: vec!["Sequía".into()],
                stats: [78, 104, 78, 159, 115, 100],
                evolutions: vec![],
            },
        },
        Creature {
            id: "digi:1".into(),
            franchise: Franchise::Digimon,
            name: "Agumon".into(),
            alt_name: None,
            dex_number: Some("#1".into()),
            image: "https://example.com/agu.png".into(),
            secondary_image: None,
            tags: vec!["Rookie".into(), "Vaccine".into(), "Reptile".into()],
            gallery: vec![],
            details: FranchiseDetails::Digimon {
                level: Some("Rookie".into()),
                attribute: Some("Vaccine".into()),
                digi_type: Some("Reptile".into()),
                x_antibody: false,
                fields: vec![],
                prior_evolutions: vec![],
                next_evolutions: vec![],
                profile: None,
            },
        },
        Creature {
            id: "digi:2".into(),
            franchise: Franchise::Digimon,
            name: "Agumon X".into(),
            alt_name: None,
            dex_number: Some("#2".into()),
            image: "https://example.com/agux.png".into(),
            secondary_image: None,
            tags: vec!["Rookie".into(), "Vaccine".into(), "X-Antibody".into()],
            gallery: vec![],
            details: FranchiseDetails::Digimon {
                level: Some("Rookie".into()),
                attribute: Some("Vaccine".into()),
                digi_type: Some("Dinosaur".into()),
                x_antibody: true,
                fields: vec![],
                prior_evolutions: vec![],
                next_evolutions: vec![],
                profile: None,
            },
        },
        Creature {
            id: "ygo:46986414".into(),
            franchise: Franchise::YuGiOh,
            name: "Dark Magician".into(),
            alt_name: Some("Effect Monster".into()),
            dex_number: Some("46986414".into()),
            image: "cards_cropped/46986414.jpg".into(),
            secondary_image: Some("cards/46986414.jpg".into()),
            tags: vec!["DARK".into(), "Spellcaster".into(), "normal".into()],
            gallery: vec![],
            details: FranchiseDetails::YuGiOh {
                card_id: 46986414,
                frame_type: "normal".into(),
                race: "Spellcaster".into(),
                attribute: Some("DARK".into()),
                level: Some(7),
                atk: Some(2500),
                def: Some(2100),
                archetype: Some("Dark Magician".into()),
                alt_card_ids: vec![46986415],
                desc: Some("The ultimate wizard in terms of attack and defense.".into()),
            },
        },
        Creature {
            id: "meda:KBT00-M".into(),
            franchise: Franchise::Medabots,
            name: "Metabee".into(),
            alt_name: Some("KBT00-M".into()),
            dex_number: Some("KBT00-M".into()),
            image: "https://example.com/metabee.png".into(),
            secondary_image: None,
            tags: vec!["Biped".into(), "Male".into()],
            gallery: vec![],
            details: FranchiseDetails::Medabots {
                model_code: "KBT00-M".into(),
                gender: Some("Male".into()),
                head: Some("Missile".into()),
                right_arm: Some("Revolver".into()),
                left_arm: Some("Submachinegun".into()),
                legs: Some("Ochitsuke".into()),
                leg_type: Some("Biped".into()),
            },
        },
        Creature {
            id: "mh:rathalos".into(),
            franchise: Franchise::MonsterHunter,
            name: "Rathalos".into(),
            alt_name: Some("Flying Wyvern".into()),
            dex_number: None,
            image: "https://example.com/rathalos.png".into(),
            secondary_image: None,
            tags: vec!["Flying Wyvern".into(), "Fire".into()],
            gallery: vec![],
            details: FranchiseDetails::MonsterHunter {
                species: "Flying Wyvern".into(),
                is_large: true,
                elements: vec!["Fire".into()],
                ailments: vec!["Poison".into()],
                weaknesses: vec!["Dragon".into()],
                games: vec!["MHW".into(), "Rise".into()],
                danger: Some("5".into()),
            },
        },
    ]
}

#[test]
fn seeded_roller_is_reproducible() {
    let data = sample_creatures();
    let filter = RollFilter::default();
    let candidates = filter_creatures(&data, &filter);

    let mut r1 = SeededRoller::from_seed(42);
    let mut r2 = SeededRoller::from_seed(42);
    let seq1: Vec<_> = (0..20)
        .map(|_| r1.pick_weighted_index(&data, &candidates, &filter))
        .collect();
    let seq2: Vec<_> = (0..20)
        .map(|_| r2.pick_weighted_index(&data, &candidates, &filter))
        .collect();
    assert_eq!(seq1, seq2);
}

#[test]
fn franchise_weighting_balances_universes_fairly() {
    // 100 Pokemon vs 1 Digimon — equal weight should still yield ~50/50!
    let mut data = Vec::new();
    for i in 0..100 {
        data.push(Creature {
            id: format!("pkmn:{i}"),
            franchise: Franchise::Pokemon,
            name: format!("Poke {i}"),
            alt_name: None,
            dex_number: None,
            image: "".into(),
            secondary_image: None,
            tags: vec![],
            gallery: vec![],
            details: FranchiseDetails::Pokemon {
                national_id: i,
                generation: 1,
                is_alt_form: false,
                abilities: vec![],
                stats: [50; 6],
                evolutions: vec![],
            },
        });
    }
    data.push(Creature {
        id: "digi:1".into(),
        franchise: Franchise::Digimon,
        name: "Agumon".into(),
        alt_name: None,
        dex_number: None,
        image: "".into(),
        secondary_image: None,
        tags: vec![],
        gallery: vec![],
        details: FranchiseDetails::Digimon {
            level: None,
            attribute: None,
            digi_type: None,
            x_antibody: false,
            fields: vec![],
            prior_evolutions: vec![],
            next_evolutions: vec![],
            profile: None,
        },
    });

    let filter = RollFilter::default();
    let pool = filter_creatures(&data, &filter);
    let mut roller = SeededRoller::from_seed(777);
    let mut counts: HashMap<Franchise, usize> = HashMap::new();
    for _ in 0..1000 {
        let idx = roller.pick_weighted_index(&data, &pool, &filter).unwrap();
        *counts.entry(data[idx].franchise).or_default() += 1;
    }
    let pkmn = *counts.get(&Franchise::Pokemon).unwrap_or(&0);
    let digi = *counts.get(&Franchise::Digimon).unwrap_or(&0);
    assert!(pkmn > 400 && pkmn < 600, "pkmn={pkmn}");
    assert!(digi > 400 && digi < 600, "digi={digi}");
}

#[test]
fn reel_places_winner_at_landing_position() {
    let pool = vec![0, 1, 2, 3, 4, 5, 6];
    let mut roller = SeededRoller::from_seed(99);
    let reel = roller.build_reel(&pool, 4, 25, 20);
    assert_eq!(reel.len(), 25);
    assert_eq!(reel[20], 4);
}

#[test]
fn search_handles_accents_and_fuzzy_matches() {
    let data = sample_creatures();
    let hits = search_creatures(&data, "electrico", None, 10);
    assert!(!hits.is_empty());
    assert_eq!(data[hits[0].index].id, "pkmn:25");

    let mut only_mh = HashSet::new();
    only_mh.insert(Franchise::MonsterHunter);
    let mh_hits = search_creatures(&data, "rthls", Some(&only_mh), 10);
    assert_eq!(mh_hits.len(), 1);
    assert_eq!(data[mh_hits[0].index].name, "Rathalos");

    // Dual-name localized alias & compact spacing matching (Digimon Wikimon)
    let dual_data = vec![
        Creature {
            id: "digi:10".into(),
            franchise: Franchise::Digimon,
            name: "Lighdramon".into(),
            alt_name: Some("Raidramon".into()),
            dex_number: Some("#556".into()),
            image: "".into(),
            secondary_image: None,
            tags: vec!["Armor".into()],
            gallery: vec![],
            details: FranchiseDetails::Digimon {
                level: Some("Armor".into()),
                attribute: Some("Free".into()),
                digi_type: Some("Beast".into()),
                x_antibody: false,
                fields: vec![],
                prior_evolutions: vec![],
                next_evolutions: vec![],
                profile: None,
            },
        },
        Creature {
            id: "digi:20".into(),
            franchise: Franchise::Digimon,
            name: "Arma Lizamon".into(),
            alt_name: Some("Armalizamon".into()),
            dex_number: Some("#1277".into()),
            image: "".into(),
            secondary_image: None,
            tags: vec!["Champion".into()],
            gallery: vec![],
            details: FranchiseDetails::Digimon {
                level: Some("Champion".into()),
                attribute: Some("Data".into()),
                digi_type: Some("Reptile".into()),
                x_antibody: false,
                fields: vec![],
                prior_evolutions: vec![],
                next_evolutions: vec![],
                profile: None,
            },
        },
        Creature {
            id: "digi:30".into(),
            franchise: Franchise::Digimon,
            name: "Omegamon".into(),
            alt_name: Some("Omnimon".into()),
            dex_number: Some("#100".into()),
            image: "".into(),
            secondary_image: None,
            tags: vec!["Mega".into()],
            gallery: vec![],
            details: FranchiseDetails::Digimon {
                level: Some("Mega".into()),
                attribute: Some("Vaccine".into()),
                digi_type: Some("Holy Knight".into()),
                x_antibody: false,
                fields: vec![],
                prior_evolutions: vec![],
                next_evolutions: vec![],
                profile: None,
            },
        },
    ];
    let rai_hits = search_creatures(&dual_data, "Raidramon", None, 5);
    assert_eq!(dual_data[rai_hits[0].index].name, "Lighdramon");
    let arma_hits = search_creatures(&dual_data, "Armalizamon", None, 5);
    assert_eq!(dual_data[arma_hits[0].index].name, "Arma Lizamon");
    let arma_sp_hits = search_creatures(&dual_data, "armaliza", None, 5);
    assert_eq!(dual_data[arma_sp_hits[0].index].name, "Arma Lizamon");
    let omni_hits = search_creatures(&dual_data, "Omnimon", None, 5);
    assert_eq!(dual_data[omni_hits[0].index].name, "Omegamon");
}

#[test]
fn filters_respect_franchise_specific_rules() {
    let data = sample_creatures();

    let mut f = RollFilter::only_franchise(Franchise::Pokemon);
    f.pokemon_include_alt_forms = false;
    let res = filter_creatures(&data, &f);
    assert_eq!(res.len(), 1);
    assert_eq!(data[res[0]].id, "pkmn:25");

    let mut f_digi = RollFilter::only_franchise(Franchise::Digimon);
    f_digi.digimon_x_antibody_only = true;
    let res_digi = filter_creatures(&data, &f_digi);
    assert_eq!(res_digi.len(), 1);
    assert_eq!(data[res_digi[0]].id, "digi:2");

    let mut f_meda = RollFilter::only_franchise(Franchise::Medabots);
    f_meda.medabot_leg_types = vec!["Biped".into()];
    assert_eq!(filter_creatures(&data, &f_meda).len(), 1);
}

#[test]
fn blueprint_url_roundtrip_and_lock_behavior() {
    let mut bp = Blueprint::from_template(BlueprintTemplate::MedabotMecha, 12345);
    bp.slots[0].creature_id = Some("meda:KBT00-M".into());
    bp.slots[0].locked = true;
    bp.slots[0].note = "Cabeza clásica".into();
    bp.slots[1].creature_id = Some("pkmn:25".into());
    bp.slots[1].shiny = true;

    bp.swap_slots(1, 2);
    assert_eq!(bp.slots[1].creature_id, None);
    assert!(!bp.slots[1].shiny);
    assert_eq!(bp.slots[2].creature_id.as_deref(), Some("pkmn:25"));
    assert!(bp.slots[2].shiny);

    let encoded_with_shiny = bp.encode_url_safe().unwrap();
    let decoded_with_shiny = Blueprint::decode_url_safe(&encoded_with_shiny).unwrap();
    assert_eq!(bp, decoded_with_shiny);
    assert!(decoded_with_shiny.slots[2].shiny);

    bp.clear_unlocked();
    assert_eq!(bp.slots[0].creature_id.as_deref(), Some("meda:KBT00-M"));
    assert_eq!(bp.slots[2].creature_id, None);
    assert!(!bp.slots[2].shiny);

    let encoded = bp.encode_url_safe().unwrap();
    let decoded = Blueprint::decode_url_safe(&encoded).unwrap();
    assert_eq!(bp, decoded);
}

#[test]
fn expanded_filters_and_weighted_reel_work() {
    let data = sample_creatures();

    // Pokémon generation, type and BST
    let mut f = RollFilter::only_franchise(Franchise::Pokemon);
    f.pokemon_generations = vec![1];
    f.pokemon_types = vec!["Fuego".into()];
    f.pokemon_min_bst = Some(500);
    let res = filter_creatures(&data, &f);
    assert_eq!(res.len(), 1);
    assert_eq!(data[res[0]].id, "pkmn:10035");
    assert!(f.active_filter_count() >= 3);

    // Yu-Gi-Oh! attribute and min ATK
    let mut f_ygo = RollFilter::only_franchise(Franchise::YuGiOh);
    f_ygo.ygo_attributes = vec!["DARK".into()];
    f_ygo.ygo_min_atk = Some(2500);
    assert_eq!(filter_creatures(&data, &f_ygo).len(), 1);
    assert_eq!(data[4].all_gallery_images("https://r2.test", false).len(), 4);

    // Medabot complete parts
    let mut f_meda = RollFilter::only_franchise(Franchise::Medabots);
    f_meda.medabot_complete_parts_only = true;
    assert_eq!(filter_creatures(&data, &f_meda).len(), 1);

    // Monster Hunter species & element
    let mut f_mh = RollFilter::only_franchise(Franchise::MonsterHunter);
    f_mh.mh_species = vec!["Flying Wyvern".into()];
    f_mh.mh_elements = vec!["Fire".into()];
    assert_eq!(filter_creatures(&data, &f_mh).len(), 1);

    // Weighted reel keeps winner at exact landing position
    let all_f = RollFilter::default();
    let pool = filter_creatures(&data, &all_f);
    let mut roller = SeededRoller::from_seed(55);
    let reel = roller.build_weighted_reel(&data, &pool, &all_f, 2, 25, 20);
    assert_eq!(reel.len(), 25);
    assert_eq!(reel[20], 2);
}

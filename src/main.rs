use std::{
    cell::Ref,
    cmp::Reverse,
    collections::{HashMap, HashSet},
    error::Error,
    f32::consts::PI,
    fs, io,
    path::{Path, PathBuf},
};

use cgmath::{
    InnerSpace, Matrix, Matrix3, Quaternion, Rad, Rotation, Rotation3, SquareMatrix, Vector2,
    Vector3, Zero, num_traits::pow,
};
use mashmap::MashMap;
use ordered_float::OrderedFloat;

fn main() -> Result<(), Box<dyn Error>> {
    let vector_angle_constant = 360.0 * 0.08333;

    let mut map_nouns = HashMap::new();
    let mut map_verbs = HashMap::new();
    let mut map_adverbs = HashMap::new();
    let mut map_adjectives = HashMap::new();
    let mut map_modals = HashMap::new();
    let mut map_predeterminers = HashMap::new();
    let mut map_interjections = HashMap::new();
    let mut map_infinitive_markers = HashMap::new();
    let mut map_wh_words = HashMap::new();
    let mut map_coordinators = HashMap::new();
    let mut map_determiners = HashMap::new();
    let mut map_prepositions = HashMap::new();

    let mut nouns = HashSet::new();
    let mut verbs = HashSet::new();
    let mut adverbs = HashSet::new();
    let mut adjectives = HashSet::new();
    let mut modals = HashSet::new();
    let mut predeterminers = HashSet::new();
    let mut interjections = HashSet::new();
    let mut infinitive_markers = HashSet::new();
    let mut wh_words = HashSet::new();
    let mut coordinators = HashSet::new();
    let mut determiners = HashSet::new();
    let mut prepositions = HashSet::new();

    let reference_data = fs::read_to_string("/home/jonelis/Downloads/sample.txt")?;
    let sample = reference_data.replace("\n", " ");
    println!("{}", sample.to_string());
    let sample_words: Vec<_> = sample.split_whitespace().collect();

    let data = fs::read_to_string("/home/jonelis/Downloads/output.txt")?;
    let all_of_words: Vec<_> = data.split("\n").collect();

    for part in all_of_words {
        let result = part.split_once("/");
        if result.is_none() {
            continue;
        }
        let (word, pos) = result.unwrap();
        if pos.starts_with("N") && sample_words.contains(&word) {
            nouns.insert(word);
        }
        if pos.starts_with("V") && sample_words.contains(&word) {
            verbs.insert(word);
        }
        if pos.starts_with("R") && sample_words.contains(&word) {
            adverbs.insert(word);
        }
        if pos.starts_with("J") && sample_words.contains(&word) {
            adjectives.insert(word);
        }
        if pos.starts_with("M") && sample_words.contains(&word) {
            modals.insert(word);
        }
        if pos.starts_with("P") && sample_words.contains(&word) {
            predeterminers.insert(word);
        }
        if pos.starts_with("U") && sample_words.contains(&word) {
            interjections.insert(word);
        }
        if pos.starts_with("T") && sample_words.contains(&word) {
            infinitive_markers.insert(word);
        }
        if pos.starts_with("W") && sample_words.contains(&word) {
            wh_words.insert(word);
        }
        if pos.starts_with("C") && sample_words.contains(&word) {
            coordinators.insert(word);
        }
        if pos.starts_with("D") && sample_words.contains(&word) {
            determiners.insert(word);
        }
        if pos.starts_with("I") && sample_words.contains(&word) {
            prepositions.insert(word);
        }
    }

    let total_words_sample = sample_words.len();

    let noun_weight = gw_wl(
        total_words_sample,
        sample_words.iter().filter(|&f| nouns.contains(f)).count() - 1,
    );

    println!("{:?}", noun_weight);
    let verb_weight = gw_wl(
        total_words_sample,
        sample_words.iter().filter(|&f| verbs.contains(f)).count() - 1,
    );
    let determiner_weight = gw_wl(
        total_words_sample,
        sample_words
            .iter()
            .filter(|&f| determiners.contains(f))
            .count()
            - 1,
    );
    let coordinator_weight = gw_wl(
        total_words_sample,
        sample_words
            .iter()
            .filter(|&f| coordinators.contains(f))
            .count()
            - 1,
    );
    let adverb_weight = gw_wl(
        total_words_sample,
        sample_words.iter().filter(|&f| adverbs.contains(f)).count() - 1,
    );
    let adjective_weight = gw_wl(
        total_words_sample,
        sample_words
            .iter()
            .filter(|&f| adjectives.contains(f))
            .count()
            - 1,
    );
    let modal_weight = gw_wl(
        total_words_sample,
        sample_words.iter().filter(|&f| modals.contains(f)).count() - 1,
    );
    let predeterminer_weight = gw_wl(
        total_words_sample,
        sample_words
            .iter()
            .filter(|&f| predeterminers.contains(f))
            .count()
            - 1,
    );
    let preposition_weight = gw_wl(
        total_words_sample,
        sample_words
            .iter()
            .filter(|&f| prepositions.contains(f))
            .count()
            - 1,
    );
    let interjection_weight = gw_wl(
        total_words_sample,
        sample_words
            .iter()
            .filter(|&f| interjections.contains(f))
            .count()
            - 1,
    );
    let wh_word_weight = gw_wl(
        total_words_sample,
        sample_words
            .iter()
            .filter(|&f| wh_words.contains(f))
            .count()
            - 1,
    );

    let infinitive_marker_weight = gw_wl(
        total_words_sample,
        sample_words
            .iter()
            .filter(|&f| infinitive_markers.contains(f))
            .count()
            - 1,
    );

    make_hashmap(&mut map_nouns, &nouns, noun_weight, vector_angle_constant);
    make_hashmap(&mut map_verbs, &verbs, verb_weight, vector_angle_constant);
    make_hashmap(
        &mut map_adverbs,
        &adverbs,
        adverb_weight,
        vector_angle_constant,
    );
    make_hashmap(
        &mut map_prepositions,
        &prepositions,
        preposition_weight,
        vector_angle_constant,
    );
    make_hashmap(
        &mut map_determiners,
        &determiners,
        determiner_weight,
        vector_angle_constant,
    );
    make_hashmap(
        &mut map_coordinators,
        &coordinators,
        coordinator_weight,
        vector_angle_constant,
    );
    make_hashmap(
        &mut map_wh_words,
        &wh_words,
        wh_word_weight,
        vector_angle_constant,
    );
    make_hashmap(
        &mut map_infinitive_markers,
        &infinitive_markers,
        infinitive_marker_weight,
        vector_angle_constant,
    );
    make_hashmap(
        &mut map_predeterminers,
        &predeterminers,
        predeterminer_weight,
        vector_angle_constant,
    );
    make_hashmap(
        &mut map_modals,
        &modals,
        modal_weight,
        vector_angle_constant,
    );
    make_hashmap(
        &mut map_adjectives,
        &adjectives,
        adjective_weight,
        vector_angle_constant,
    );
    make_hashmap(
        &mut map_interjections,
        &interjections,
        interjection_weight,
        vector_angle_constant,
    );

    let mut checking_map = HashMap::new();

    checking_map.extend(map_nouns.into_iter());
    checking_map.extend(map_determiners.into_iter());
    checking_map.extend(map_wh_words.into_iter());
    checking_map.extend(map_coordinators.into_iter());
    checking_map.extend(map_infinitive_markers.into_iter());
    checking_map.extend(map_interjections.into_iter());
    checking_map.extend(map_predeterminers.into_iter());
    checking_map.extend(map_modals.into_iter());
    checking_map.extend(map_adjectives.into_iter());
    checking_map.extend(map_adverbs.into_iter());
    checking_map.extend(map_verbs.into_iter());

    let sentances: Vec<_> = sample
        .split(&['?', '.', '!'])
        .map(|a| {
            let b = a.trim_matches(',').to_lowercase();
            let c = b.split_whitespace().collect::<Vec<_>>();
            c.iter()
                .map(|sw| *checking_map.get(sw).unwrap_or(&Vector3::zero()))
                .enumerate()
                .fold(Vector3::zero(), |acc, val| (acc + val.1) * pow(10.0, val.0))
        })
        .collect();

    let mut sentance_map = HashMap::new();

    for sentance in sentances.iter().enumerate() {
        let next = sentances.get(sentance.0 + 1);
        if next.is_some() {
            sentance_map.insert(ord_vec(sentance.1), ord_vec(next.unwrap()));
        }
    }

    let mut input = String::new();
    io::stdin().read_line(&mut input)?;
    let complete_input: Vec<_> = input.trim().trim_matches(',').split_whitespace().collect();
    let input_len = complete_input.len();
    let parsed_input = complete_input
        .iter()
        .map(|sw| *checking_map.get(sw).unwrap_or(&Vector3::zero()))
        .enumerate()
        .fold(Vector3::zero(), |acc, val| (acc + val.1) * pow(10.0, val.0));

    println!("{:?}", parsed_input);

    let mut similarity_map = HashMap::new();

    for key in sentance_map.clone().into_keys() {
        similarity_map.insert(key, similarity(parsed_input, norm_vec(&key)));
    }
    // let chaos = 0.9 + fastrand::f32() * 0.1;
    let ref_resp = norm_vec(
        similarity_map
            .iter()
            .max_by_key(|&f| OrderedFloat(*f.1))
            .map(|f| f.0)
            .unwrap(),
    );
    let values: Vec<_> = checking_map.values().collect();

    let rev_map = reverse(checking_map.clone());
    let response_ammount = 10;
    loop {
        for o in 0..response_ammount {
            loop {
                let mut response_vector = Vector3::zero();
                let mut response = String::new();
                let response_len = fastrand::usize(input_len - 1..input_len + 1);
                for _ in 0..response_len {
                    if values.len() > 0 {
                        let rand_vec = *values[fastrand::usize(0..values.len())];
                        response_vector = (response_vector + rand_vec);
                        let next = rev_map.get(&ord_vec(&rand_vec)).unwrap();
                        response = response.to_string() + " " + next;
                    }
                }
                if similarity(response_vector, ref_resp) > 0.99999 {
                    println!("response: {}", response.trim().to_string());
                    if o == (response_ammount - 1) {
                        io::stdin().read_line(&mut input)?;
                    }
                    break;
                } else {
                    continue;
                }
            }
        }
    }
    Ok(())
}
pub fn reverse<'a>(
    map: HashMap<&'a str, Vector3<f32>>,
) -> HashMap<Vector3<OrderedFloat<f32>>, &'a str> {
    let mut new = HashMap::new();
    for (k, v) in map {
        new.insert(ord_vec(&v), k);
    }
    new
}

pub fn similarity(vector1: Vector3<f32>, vector2: Vector3<f32>) -> f32 {
    // let dot = vector1.dot(vector2);
    let mag1 = vector1.normalize().magnitude();
    let mag2 = vector2.normalize().magnitude();

    let mut ls = 0.0;

    if mag1 == 0.0 || mag2 == 0.0 {
        return 0.0;
    }

    if mag1 >= mag2 {
        ls = mag2 / mag1;
    } else if mag2 >= mag1 {
        ls = mag1 / mag2;
    }

    pow(ls, 4)
}

pub fn ord_vec(vector: &Vector3<f32>) -> Vector3<OrderedFloat<f32>> {
    Vector3::new(
        OrderedFloat(vector.x),
        OrderedFloat(vector.y),
        OrderedFloat(vector.z),
    )
}

pub fn norm_vec(vector: &Vector3<OrderedFloat<f32>>) -> Vector3<f32> {
    Vector3::new(vector.x.0, vector.y.0, vector.z.0)
}
pub fn gw_wl(reference: usize, current: usize) -> f32 {
    pow(1.0 - (current as f32 / reference as f32), 1)
}

pub fn make_hashmap<'a>(
    map: &mut HashMap<&'a str, Vector3<f32>>,
    set: &HashSet<&'a str>,
    weight: f32,
    posdeg: f32,
) {
    let mut p_i = 0.0;

    for el in set {
        let p = 360.0 / set.len() as f32;
        let rotationz = Quaternion::from_axis_angle(Vector3::unit_z(), Rad(p_i * PI / 180.0));
        let rotationy = Quaternion::from_axis_angle(Vector3::unit_y(), Rad(posdeg * PI / 180.0));
        let vector = rotationy.rotate_vector(rotationz.rotate_vector(Vector3::unit_x() * weight));
        let final_vector = Vector3::new(vector.x, vector.y, vector.z);
        map.insert(el, final_vector);
        p_i += p;
    }
}

use std::{collections::HashSet, error::Error, fs, io::stdin};

use tts::Tts;

fn main() -> Result<(), Box<dyn Error>> {
    let data = fs::read_to_string("/home/jonelis/Downloads/output.txt").unwrap();
    // let all_words: Vec<_> = data
    //     .split_whitespace()
    //     .map(|s| {
    //         let w: Vec<_> = s.split("/").collect();
    //         return w[0];
    //     })
    //     .collect();
    let all_of_words: Vec<_> = data.split("\n").collect();

    let mut nn = Vec::new(); // Noun, singular or mass               (NN)
    let mut nns = Vec::new(); // Noun, plural                         (NNS)
    let mut nnp = Vec::new(); // Proper noun, singular                (NNP)
    let mut nnps = Vec::new(); // Proper noun, plural                  (NNPS)

    let mut vb = Vec::new(); // Verb, base form                      (VB)
    let mut vbd = Vec::new(); // Verb, past tense                     (VBD)
    let mut vbg = Vec::new(); // Verb, gerund/present participle      (VBG)
    let mut vbn = Vec::new(); // Verb, past participle                (VBN)
    let mut vbp = Vec::new(); // Verb, non‑3rd person singular present(VBP)
    let mut vbz = Vec::new(); // Verb, 3rd person singular present    (VBZ)

    let mut rb = Vec::new(); // Adverb, basic                        (RB)
    let mut rbr = Vec::new(); // Adverb, comparative                  (RBR)
    let mut rbs = Vec::new(); // Adverb, superlative                  (RBS)

    let mut jj = Vec::new(); // Adjective, base                      (JJ)
    let mut jjr = Vec::new(); // Adjective, comparative               (JJR)
    let mut jjs = Vec::new(); // Adjective, superlative               (JJS)

    let mut md = Vec::new(); // Modal verb                           (MD)

    let mut pdt = Vec::new(); // Predeterminer                        (PDT)
    let mut pos = Vec::new(); // Possessive ending                    (POS)
    let mut prp = Vec::new(); // Personal pronoun                     (PRP)
    let mut prp_dollar = Vec::new(); // Possessive pronoun               (PRP$)
    let mut rp = Vec::new(); // Particle                             (RP)

    let mut uh = Vec::new(); // Interjection                         (UH)

    let mut to = Vec::new(); // Infinitival “to”                     (TO)

    let mut wdt = Vec::new(); // Wh‑determiner                        (WDT)
    let mut wp = Vec::new(); // Wh‑pronoun                           (WP)
    let mut wp_dollar = Vec::new(); // Possessive wh‑pronoun            (WP$)
    let mut wrb = Vec::new(); // Wh‑adverb                            (WRB)

    let mut cc = Vec::new(); // Coordinating conjunction             (CC)

    let mut dt = Vec::new(); // Determiner                           (DT)
    let mut cd = Vec::new(); // Cardinal number                      (CD)

    let mut ex = Vec::new(); // Existential “there”                  (EX)

    let mut fw = Vec::new(); // Foreign word                         (FW)

    let mut in_ = Vec::new(); // Preposition/subordinating conjunction(IN)

    let mut ls = Vec::new(); // List item marker                     (LS)

    let mut sym = Vec::new(); // Symbol                               (SYM)

    for part in all_of_words {
        let Some((word, tag)) = part.split_once('/') else {
            continue;
        };

        match tag {
            "NN" => nn.push(word),
            "NNS" => nns.push(word),
            "NNP" => nnp.push(word),
            "NNPS" => nnps.push(word),

            "VB" => vb.push(word),
            "VBD" => vbd.push(word),
            "VBG" => vbg.push(word),
            "VBN" => vbn.push(word),
            "VBP" => vbp.push(word),
            "VBZ" => vbz.push(word),

            "RB" => rb.push(word),
            "RBR" => rbr.push(word),
            "RBS" => rbs.push(word),

            "JJ" => jj.push(word),
            "JJR" => jjr.push(word),
            "JJS" => jjs.push(word),

            "MD" => md.push(word),

            "PDT" => pdt.push(word),
            "POS" => pos.push(word),
            "PRP" => prp.push(word),
            "PRP$" => prp_dollar.push(word),
            "RP" => rp.push(word),

            "UH" => uh.push(word),

            "TO" => to.push(word),

            "WDT" => wdt.push(word),
            "WP" => wp.push(word),
            "WP$" => wp_dollar.push(word),
            "WRB" => wrb.push(word),

            "CC" => cc.push(word),

            "DT" => dt.push(word),
            "CD" => cd.push(word),

            "EX" => ex.push(word),

            "FW" => fw.push(word),

            "IN" => in_.push(word),

            "LS" => ls.push(word),

            "SYM" => sym.push(word),
            _ => {}
        }
    }
    let mut tts = Tts::default()?;
    tts.set_pitch(fastrand::f32())?;
    tts.set_rate(fastrand::f32())?;
    tts.set_volume(0.1)?;
    let voices = tts.voices()?;
    let filtered_voices: Vec<_> = voices
        .iter()
        .filter(|v| {
            v.name().to_lowercase().contains("female") && v.language().to_lowercase().contains("en")
        })
        .collect();
    let voice = filtered_voices[fastrand::usize(..filtered_voices.len())];

    tts.set_voice(voice)?;

    println!("{:?}", ex);

    prp.push("I");
    ex.push("there");
    let mark = vec!["?", "!", "."];

    let question_0 = vec![&wrb, &md, &prp, &rb, &vb]; // “How can I quickly run?”

    let sentence_0 = vec![&prp, &vbp, &vbg]; // “I am running.”

    let sentence_1 = vec![&prp, &md, &vb]; // “You must go.”

    let sentence_2 = vec![&prp, &vbz, &jj]; // “She is happy.”

    let question_1 = vec![&wrb, &vbz, &prp, &vb]; // “When does he arrive?”

    let question_2 = vec![&md, &prp, &vb]; // “Can I help?”

    let imperative_0 = vec![&vb, &prp]; // “Come you.” (rare, but grammatical)

    let imperative_1 = vec![&md, &vb]; // “Please sit.”

    let statement_0 = vec![&prp, &vbd]; // “I walked.”

    let statement_1 = vec![&prp, &vbd, &vbg]; // “She was dancing.”

    let future_0 = vec![&prp, &md, &vb]; // “They will travel.”

    let conditional_0 = vec![&md, &prp, &vb]; // “Would you join?”

    let existential_0 = vec![&ex, &vbp, &jj]; // “There are many.”

    let existential_1 = vec![&ex, &vbp, &nns]; // “There were dogs.”

    let question_3 = vec![&wrb, &md, &prp, &vb]; // “Why must you stay?”

    let question_4 = vec![&wrb, &vb, &to, &vb]; // “How can to solve?” (rare; more natural: “How can we solve?” using PRP)

    let sentence_3 = vec![&nn, &vbz, &jj]; // “Time is precious.”

    let coordinated_0 = vec![&prp, &vbp, &cc, &vbp]; // “I am and am.” (example structure)

    let prep_phrase_0 = vec![&prp, &vbp, &in_, &dt, &nn]; // “She is in the garden.”

    let front_adv_0 = vec![&rb, &prp, &vbz, &jj]; // “Quickly she is ready.”

    let interjection_0 = vec![&uh, &prp, &vbz, &rb, &jj]; // “Wow, he is really great.”

    let sentences = vec![
        question_0,
        sentence_0,
        sentence_1,
        sentence_2,
        question_1,
        question_2,
        imperative_0,
        imperative_1,
        statement_0,
        statement_1,
        future_0,
        conditional_0,
        existential_0,
        existential_1,
        question_3,
        question_4,
        sentence_3,
        coordinated_0,
        prep_phrase_0,
        front_adv_0,
        interjection_0,
    ];

    let mut input = String::new();
    let mut output = String::new();
    loop {
        input.clear();
        stdin().read_line(&mut input).expect("Failed to read line");

        let input_vec: Vec<&str> = input.split_whitespace().collect();
        for n in 0..1 {
            loop {
                output.clear();
                let mut output_vec: Vec<&str> = vec![];
                let random_sentence = fastrand::usize(0..sentences.len());
                for i in 0..sentences[random_sentence].len() as usize {
                    let last = sentences[random_sentence][i].len();
                    if last > 0 {
                        let random_index = fastrand::usize(0..sentences[random_sentence][i].len());
                        output_vec.push(sentences[random_sentence][i][random_index]);
                    }

                    // let out_index = fastrand::usize(0..output_vec.len());
                    // let in_index = fastrand::usize(0..input_vec.len());

                    // if fastrand::f32() > 0.5 && !output_vec.contains(&input_vec[in_index]) {
                    //     output_vec.insert(out_index, input_vec[in_index]);
                    // }
                }
                for word in &output_vec {
                    let word = " ".to_string() + word;
                    output += word.as_str();
                }

                println!("{}", output.as_str());
                // tts.speak(&output, false)?;

                break;
            }
        }
    }
}

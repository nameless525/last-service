//! Dialogue and corresponding notebook pages. Each line gets one uninterrupted
//! reading interval, including lines over a cut to the person who is listening.
use super::{Chapter, NAO, RIN};
pub(super) const INTRO: [(&str, &str); 4] = [
    ("STATION PA", "For your safety, face the nearest speaker."),
    (RIN, "Everyone who heard the order turned. Then they fed."),
    (NAO, "Rin? It's your sister. I've got forty patients."),
    (RIN, "Keep driving. I'll cut the broadcast."),
];

pub(super) const NIGHTS: [Chapter; 6] = [
    Chapter {
        title: "The spare key",
        journal: [
            "Nao lost her key so often we made up a knock.",
            "Two quick taps. Wait a breath. One more.",
        ],
        signals: [
            "Two flashes. A pause. One more. Nao's knock.",
            "I'm on the hospital train. Dad's with me.",
        ],
        departure: &[
            "Dad wired the guard's bell to a light.",
            "There. That's him asking to come in.",
            "He taught us that the day you lost your key.",
        ],
    },
    Chapter {
        title: "Second pass",
        journal: [
            "Dad walked every platform twice. Once for the stragglers,",
            "once for the ones too scared to call out.",
        ],
        signals: [
            "Dad left his watch in the cab.",
            "I can hear you calling from under the train.",
        ],
        departure: &[
            "Dad, the platform's empty.",
            "You only walked it once, love.",
            "Rin? Hold still. I'll get you out.",
        ],
    },
    Chapter {
        title: "A borrowed voice",
        journal: [
            "My sister sent a picture of the thing Dad pulled out.",
            "It had a loudspeaker where its throat should be.",
        ],
        signals: [
            "It bit him. Right through the glove.",
            "I've got him in the guard's van.",
        ],
        departure: &[
            "That thing had my voice.",
            "I told him it wasn't you.",
            "He keeps trying to get back under there.",
        ],
    },
    Chapter {
        title: "Through the glass",
        journal: [
            "A nurse wrote our names on the glass in soap.",
            "He rubbed mine out with the heel of his hand.",
        ],
        signals: [
            "Dad's been quiet since the last stop.",
            "I put my hand where he put his.",
        ],
        departure: &[
            "I asked him to knock if he knew me.",
            "Two. A pause. One more.",
            "Now they're doing it at every window.",
        ],
    },
    Chapter {
        title: "The coupling pin",
        journal: [
            "Quarantine counts heartbeats. Forty patients, two crew.",
            "Forty-three and the gate stays shut.",
        ],
        signals: [
            "I can see your jacket across the tracks.",
            "Come aboard. We need to talk about Dad.",
        ],
        departure: &[
            "One infected aboard and the gate stays shut.",
            "I'll pull the pin. You keep your eyes ahead.",
            "Rin, you can only pull it from his side.",
        ],
    },
    Chapter {
        title: "The final gate",
        journal: [
            "I found a pencilled note in Dad's maintenance book.",
            "If the rear car sticks, kick the pin. Hard.",
        ],
        signals: [
            "I can't lose both of you.",
            "Tower's dead. Dad's standing up.",
        ],
        departure: &[
            "Dad, open up. Let me do it.",
            "Two taps. A breath. One more.",
            "He kicked the pin out himself.",
            "At dawn we walk the platform twice.",
        ],
    },
];

pub(super) const SPEAKERS: [[&str; 3]; 6] = [
    [NAO, NAO, RIN],
    [NAO, "DAD", "DAD"],
    [RIN, NAO, NAO],
    [NAO, RIN, NAO],
    [NAO, RIN, NAO],
    [RIN, RIN, NAO],
];

pub(super) fn sighting(kind: u8) -> &'static str {
    match kind {
        25 => "Seraph unfolded above us. I looked away from its eyes.",
        26 => "The Maw could taste us from a platform away.",
        27 => "The Procession screamed out of every window.",
        28 => "The Hart grew hands where its antlers should be.",
        29 => "The Lure drew me close. A woman blinked inside its mouth.",
        30 => "The Choir took a second breath. All seven mouths.",
        35 => "Vesper marked the spot where I stood. I stepped aside.",
        36 => "Ossuary left a trail of acid shining on the sleepers.",
        37 => "Muzzle feinted left. I waited for the leap.",
        38 => "Bisque scattered dolls at my feet. Three little mines.",
        39 => "Auntie waved. I blinked and she was right beside me.",
        40 => "Brood opened like a nest. I aimed between its eyes.",
        41 => "The Tenant speared the wall with its tongue.",
        42 => "Pall lifted its shroud. A face looked up from the hem.",
        43 => "Pelt sprang twice. I had to change direction.",
        44 => "Skim slid under my boots as I jumped.",
        45 => "Knell struck the ground one finger at a time.",
        46 => "Slicker appeared behind me. I kept moving.",
        47 => "Porter held out a key. Four mouths asked for my name.",
        48 => "Baggage popped its latches. I heard people inside.",
        49 => "Brocade unrolled itself. I jumped when the teeth came.",
        50 => "Voyeur focused. I looked away just in time.",
        51 => "Linen kept smiling. I saw whose hands they were.",
        52 => "Drain caught my ankle in a braid of wet hair.",
        53 => "Lullaby sank on its springs. My legs went heavy.",
        54 => "Operator had six open lines. All of them rang at once.",
        55 => "Threshold slammed shut. Fingers stayed in the gap.",
        56 => "The Heir slept through it. The chair was wide awake.",
        _ => "The signal broke up before I got a good look.",
    }
}

use super::*;
use crate::services::player::{Command, Player};
use std::sync::{Arc, Mutex};

fn edit(player: &Player, action: Edit) -> Result<(), EqError> {
    let (tx, rx) = tokio::sync::oneshot::channel();
    assert!(player.send(Command::Eq(action, tx)));
    rx.blocking_recv().unwrap()
}

#[test]
fn profiles_keep_original_curves_after_unsaved_restart() {
    let dir = tempfile::tempdir().unwrap();
    let open = || {
        let db = Arc::new(Mutex::new(crate::db::open(dir.path()).unwrap()));
        let library = Arc::new(Library::new(dir.path(), db).unwrap());
        let player = Player::start(library.clone(), 17, |_, _| {}).unwrap();
        (player, library)
    };
    let mut a = EqCurve {
        preamp: -3.,
        ..Default::default()
    };
    a.bands[1] = 5.;
    a.frequencies[1] = 77;
    a.q[1] = 0.75;
    a.highpass.enabled = true;
    a.highpass.frequency = 80;
    a.lowpass.frequency = 9000;
    let mut b = EqCurve::default();
    b.bands[7] = -4.5;
    b.frequencies[7] = 3500;
    b.q[7] = 8.;
    b.lowpass.enabled = true;
    b.lowpass.q = 3.5;
    let (player, library) = open();
    assert!(!EqState::restore(&library).unwrap().enabled);
    edit(&player, Edit::Curve(Box::new(a))).unwrap();
    edit(&player, Edit::Save(Some("Bass".into()))).unwrap();
    let first = library.eq_profiles().unwrap()[0].id;
    edit(&player, Edit::Enabled(true)).unwrap();
    edit(&player, Edit::Curve(Box::new(b))).unwrap();
    assert_eq!(
        edit(&player, Edit::Save(Some(" BASS ".into()))),
        Err(EqError::DuplicateName)
    );
    edit(&player, Edit::Save(Some("Treble".into()))).unwrap();
    let second = library.eq_profiles().unwrap()[1].id;
    edit(&player, Edit::Curve(Box::default())).unwrap();
    player.flush();
    drop((player, library));

    let (player, library) = open();
    let state = EqState::restore(&library).unwrap();
    assert!(state.enabled && state.dirty);
    assert_eq!(state.profile_id, Some(second));
    assert_eq!(state.curve, EqCurve::default());
    for (id, expected) in [(first, a), (second, b)] {
        edit(&player, Edit::Load(id)).unwrap();
        // The copy saved in the background may still be on its way.
        player.flush();
        let state = EqState::restore(&library).unwrap();
        assert!(state.enabled && !state.dirty);
        assert_eq!(state.curve, expected);
    }
    edit(&player, Edit::Rename(second, "Soft".into())).unwrap();
    assert_eq!(library.eq_profiles().unwrap()[1].name, "Soft");
    edit(&player, Edit::Curve(Box::new(a))).unwrap();
    edit(&player, Edit::Save(None)).unwrap();
    edit(&player, Edit::Delete(second)).unwrap();
    let state = EqState::restore(&library).unwrap();
    assert_eq!(state.profile_id, None);
    assert_eq!(state.curve, a);
    assert!(state.dirty);
    assert_eq!(
        edit(&player, Edit::Load(second)),
        Err(EqError::MissingProfile)
    );
    assert_eq!(library.eq_profiles().unwrap().len(), 1);
}

#[test]
fn rejects_nonfinite_out_of_bounds_and_wrong_length() {
    let mut curve = EqCurve::default();
    curve.highpass.frequency = 0;
    assert_eq!(curve.validate(), Err(EqError::InvalidFrequency));
    curve.highpass.frequency = 20;
    curve.lowpass.q = f64::NAN;
    assert_eq!(curve.validate(), Err(EqError::InvalidQ));
    for invalid in [f64::NAN, f64::INFINITY, 0., 0.09, 10.01] {
        let mut curve = EqCurve::default();
        curve.q[3] = invalid;
        assert_eq!(curve.validate(), Err(EqError::InvalidQ));
    }
    for hz in [0, 19, 20001, u32::MAX] {
        let mut curve = EqCurve::default();
        curve.frequencies[2] = hz;
        assert_eq!(curve.validate(), Err(EqError::InvalidFrequency));
    }
    for invalid in [f64::NAN, f64::INFINITY, -13., 12.5] {
        let mut curve = EqCurve::default();
        curve.bands[9] = invalid;
        assert_eq!(curve.validate(), Err(EqError::InvalidGain));
    }
    assert!(serde_json::from_str::<EqCurve>(r#"{"preamp":0,"bands":[0,0]}"#).is_err());
    assert_eq!(
        EqCurve {
            preamp: -25.,
            ..Default::default()
        }
        .validate(),
        Err(EqError::InvalidGain)
    );
}

#[test]
fn legacy_profiles_and_live_settings_use_original_centers_until_edited() {
    let dir = tempfile::tempdir().unwrap();
    let db = crate::db::open(dir.path()).unwrap();
    db.execute_batch(r#"
        INSERT INTO eq_profiles(name,name_key,layout_version,preamp,bands)
        VALUES('Legacy','legacy',1,-2,'[0,3,0,0,0,0,0,0,0,0]');
        INSERT INTO eq_profiles(name,name_key,layout_version,preamp,bands)
        VALUES('Pairs','pairs',2,0,'[[40,2],[62,0],[125,0],[250,0],[500,0],[1000,0],[2000,0],[4000,0],[8000,0],[16000,0]]');
        INSERT INTO settings(key,value) VALUES('eq_live_v1',
        '{"enabled":true,"curve":{"preamp":-2,"bands":[0,3,0,0,0,0,0,0,0,0]},"profile_id":1,"dirty":false}');
    "#).unwrap();
    let library = Library::new(dir.path(), Arc::new(Mutex::new(db))).unwrap();
    let mut state = EqState::restore(&library).unwrap();
    assert!(!state.dirty);
    assert_eq!(state.curve.frequencies, default_frequencies());
    assert_eq!(state.curve.q, legacy_q());
    let mut changed = state.curve;
    changed.frequencies[1] = 90;
    assert!(!changed.highpass.enabled && !changed.lowpass.enabled);
    state
        .apply(&library, Edit::Curve(Box::new(changed)))
        .unwrap();
    assert!(state.dirty);
    state.persist(&library.write().unwrap()).unwrap();
    let mut state = EqState::restore(&library).unwrap();
    assert_eq!(state.curve, changed);
    assert!(state.dirty);
    state.apply(&library, Edit::Save(None)).unwrap();
    state.apply(&library, Edit::Load(1)).unwrap();
    assert_eq!(state.curve, changed);
    assert!(!state.dirty);
    state.apply(&library, Edit::Load(2)).unwrap();
    assert_eq!(state.curve.frequencies[0], 40);
    assert_eq!(state.curve.q, legacy_q());
    let mut narrower = state.curve;
    narrower.q[0] = 6.;
    state
        .apply(&library, Edit::Curve(Box::new(narrower)))
        .unwrap();
    assert!(state.dirty);
    state.apply(&library, Edit::Save(None)).unwrap();
    state.apply(&library, Edit::Load(2)).unwrap();
    assert_eq!(state.curve, narrower);
}

#[test]
fn new_and_untouched_flat_curves_use_broad_q() {
    let dir = tempfile::tempdir().unwrap();
    let db = crate::db::open(dir.path()).unwrap();
    let library = Library::new(dir.path(), Arc::new(Mutex::new(db))).unwrap();
    let mut state = EqState::restore(&library).unwrap();
    assert_eq!(state.curve.q, [0.5; 10]);
    state.curve.q = legacy_q();
    state.persist(&library.write().unwrap()).unwrap();
    assert_eq!(EqState::restore(&library).unwrap().curve.q, [0.5; 10]);
    state.dirty = true;
    state.persist(&library.write().unwrap()).unwrap();
    assert_eq!(EqState::restore(&library).unwrap().curve.q, legacy_q());
}

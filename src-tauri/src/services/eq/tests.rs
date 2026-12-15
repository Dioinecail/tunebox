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
    let mut b = EqCurve::default();
    b.bands[7] = -4.5;
    let (player, library) = open();
    assert!(!EqState::restore(&library).unwrap().enabled);
    edit(&player, Edit::Curve(a)).unwrap();
    edit(&player, Edit::Save(Some("Bass".into()))).unwrap();
    let first = library.eq_profiles().unwrap()[0].id;
    edit(&player, Edit::Enabled(true)).unwrap();
    edit(&player, Edit::Curve(b)).unwrap();
    assert_eq!(
        edit(&player, Edit::Save(Some(" BASS ".into()))),
        Err(EqError::DuplicateName)
    );
    edit(&player, Edit::Save(Some("Treble".into()))).unwrap();
    let second = library.eq_profiles().unwrap()[1].id;
    edit(&player, Edit::Curve(EqCurve::default())).unwrap();
    player.flush();
    drop((player, library));

    let (player, library) = open();
    let state = EqState::restore(&library).unwrap();
    assert!(state.enabled && state.dirty);
    assert_eq!(state.profile_id, Some(second));
    assert_eq!(state.curve, EqCurve::default());
    for (id, expected) in [(first, a), (second, b)] {
        edit(&player, Edit::Load(id)).unwrap();
        let state = EqState::restore(&library).unwrap();
        assert!(state.enabled && !state.dirty);
        assert_eq!(state.curve, expected);
    }
    edit(&player, Edit::Rename(second, "Soft".into())).unwrap();
    assert_eq!(library.eq_profiles().unwrap()[1].name, "Soft");
    edit(&player, Edit::Curve(a)).unwrap();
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

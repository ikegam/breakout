use breakout_engine::*;

const STEP: f64 = 1.0 / 120.0;

/// Play with a paddle that chases the lowest ball, checking every step. Returns the last score and level.
fn play(seed: u32, minutes: f64) -> (f64, f64) {
    let mut game = Game::new(seed, true);
    game.reset();
    for step in 0..(minutes * 60.0 / STEP) as u32 {
        let lowest = game.view.balls.iter().filter(|b| b.active != 0.0).min_by(|a, b| a.y.total_cmp(&b.y));
        // Off-centre by a slowly changing amount, so no rally repeats forever.
        let sway = (step as f64 * 0.003).sin() * 1.4;
        let target = lowest.map(|b| b.x + sway);
        game.update(STEP, Input { steer: 0.0, target, launch: true });
        if step % 2 == 0 {
            game.animate(STEP * 2.0, Scene::Playing);
        }

        for b in game.view.balls.iter().filter(|b| b.active != 0.0) {
            assert!(b.x.is_finite() && b.y.is_finite(), "seed {seed} step {step}: ball lost its mind");
            // A brick may nudge a ball into the wall for one step; the wall pushes it back on the next.
            assert!(b.x >= LEFT - BALL_R && b.x <= RIGHT + BALL_R && b.y <= TOP + BALL_R, "seed {seed} step {step}: ball left at {}, {}", b.x, b.y);
        }
        let over = game.view.events[..game.view.event_count as usize].iter().any(|e| e[0] == 4.0);
        game.view.event_count = 0.0;
        if over {
            assert_eq!(game.view.status.lives, 0.0);
            break;
        }
    }
    (game.view.status.score, game.view.status.level)
}

#[test]
fn balls_stay_on_the_board() {
    let results: Vec<_> = (1..=12).map(|seed| play(seed, 4.0)).collect();
    assert!(results.iter().all(|r| r.0 > 0.0), "{results:?}");
    assert!(results.iter().any(|r| r.1 > 1.0), "no round ever cleared a board: {results:?}");
}

#[test]
fn one_seed_plays_one_round() {
    assert_eq!(play(7, 1.0), play(7, 1.0));
}

#[test]
fn every_board_is_whole() {
    for (name, art) in layout::LAYOUTS {
        assert!(art.iter().all(|line| line.len() == COLS), "{name} has a crooked row");
    }
    for board in layout::all() {
        assert!(!board.cages.is_empty(), "{} has no cage", board.name);
        assert!(board.cages.iter().all(|cage| !cage.doors.is_empty()), "{} has a sealed cage", board.name);
    }
}

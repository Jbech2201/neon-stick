use serde::Serialize;

const ARENA: f32 = 42.0;
const PLAYER_R: f32 = 1.15;
const DT: f32 = 1.0 / 60.0;

#[derive(Clone, Copy, Default)]
pub struct Input {
    pub lx: f32,
    pub ly: f32,
    pub rx: f32,
    pub ry: f32,
    pub boost: bool,
    pub dash: bool,
    pub fire: bool,
    pub start: bool,
}

#[derive(Clone, Serialize)]
pub struct PlayerSnap {
    pub x: f32,
    pub z: f32,
    pub yaw: f32,
    pub hp: f32,
    pub max_hp: f32,
    pub boost: f32,
    pub dash_cd: f32,
    pub shield: f32,
    pub rapid: f32,
    pub alive: bool,
    pub invuln: f32,
}

#[derive(Clone, Serialize)]
pub struct EnemySnap {
    pub id: u32,
    pub kind: u8,
    pub x: f32,
    pub z: f32,
    pub yaw: f32,
    pub hp: f32,
    pub max_hp: f32,
}

#[derive(Clone, Serialize)]
pub struct ShotSnap {
    pub id: u32,
    pub x: f32,
    pub z: f32,
    pub yaw: f32,
    pub friendly: bool,
}

#[derive(Clone, Serialize)]
pub struct PickupSnap {
    pub id: u32,
    pub kind: u8,
    pub x: f32,
    pub z: f32,
}

#[derive(Clone, Serialize)]
pub struct PillarSnap {
    pub x: f32,
    pub z: f32,
    pub w: f32,
    pub d: f32,
    pub h: f32,
}

#[derive(Clone, Serialize)]
pub struct FxSnap {
    pub kind: u8,
    pub x: f32,
    pub z: f32,
}

#[derive(Clone, Serialize)]
pub struct Snapshot {
    pub t: u64,
    pub phase: u8,
    pub wave: u32,
    pub score: u32,
    pub combo: u32,
    pub best: u32,
    pub stick: bool,
    pub player: PlayerSnap,
    pub enemies: Vec<EnemySnap>,
    pub shots: Vec<ShotSnap>,
    pub pickups: Vec<PickupSnap>,
    pub pillars: Vec<PillarSnap>,
    pub fx: Vec<FxSnap>,
}

struct Player {
    x: f32,
    z: f32,
    vx: f32,
    vz: f32,
    yaw: f32,
    hp: f32,
    max_hp: f32,
    boost: f32,
    dash_cd: f32,
    dash_held: bool,
    fire_cd: f32,
    shield: f32,
    rapid: f32,
    alive: bool,
    invuln: f32,
}

struct Enemy {
    id: u32,
    kind: u8,
    x: f32,
    z: f32,
    vx: f32,
    vz: f32,
    yaw: f32,
    hp: f32,
    max_hp: f32,
    fire_cd: f32,
    touch_cd: f32,
}

struct Shot {
    id: u32,
    x: f32,
    z: f32,
    vx: f32,
    vz: f32,
    yaw: f32,
    life: f32,
    friendly: bool,
    dmg: f32,
}

struct Pickup {
    id: u32,
    kind: u8,
    x: f32,
    z: f32,
    life: f32,
}

struct Pillar {
    x: f32,
    z: f32,
    w: f32,
    d: f32,
    h: f32,
}

pub struct Game {
    tick: u64,
    phase: u8,
    wave: u32,
    score: u32,
    combo: u32,
    combo_t: f32,
    best: u32,
    spawn_left: u32,
    spawn_cd: f32,
    wave_delay: f32,
    next_id: u32,
    rng: u32,
    player: Player,
    enemies: Vec<Enemy>,
    shots: Vec<Shot>,
    pickups: Vec<Pickup>,
    pillars: Vec<Pillar>,
    fx: Vec<FxSnap>,
    start_held: bool,
}

impl Game {
    pub fn new() -> Self {
        let mut g = Self {
            tick: 0,
            phase: 0,
            wave: 0,
            score: 0,
            combo: 0,
            combo_t: 0.0,
            best: 0,
            spawn_left: 0,
            spawn_cd: 0.0,
            wave_delay: 0.0,
            next_id: 1,
            rng: 0xC0FFEE,
            player: Player {
                x: 0.0,
                z: 0.0,
                vx: 0.0,
                vz: 0.0,
                yaw: 0.0,
                hp: 100.0,
                max_hp: 100.0,
                boost: 1.0,
                dash_cd: 0.0,
                dash_held: false,
                fire_cd: 0.0,
                shield: 0.0,
                rapid: 0.0,
                alive: true,
                invuln: 0.0,
            },
            enemies: Vec::new(),
            shots: Vec::new(),
            pickups: Vec::new(),
            pillars: Vec::new(),
            fx: Vec::new(),
            start_held: false,
        };
        g.build_arena();
        g
    }

    fn rand(&mut self) -> f32 {
        self.rng = self.rng.wrapping_mul(1664525).wrapping_add(1013904223);
        (self.rng >> 8) as f32 / 16_777_215.0
    }

    fn id(&mut self) -> u32 {
        let id = self.next_id;
        self.next_id = self.next_id.wrapping_add(1);
        id
    }

    fn build_arena(&mut self) {
        let spots = [
            (-16.0, -12.0, 3.2, 3.2, 5.5),
            (16.0, -12.0, 3.2, 3.2, 5.5),
            (-16.0, 12.0, 3.2, 3.2, 5.5),
            (16.0, 12.0, 3.2, 3.2, 5.5),
            (0.0, -22.0, 6.5, 2.4, 3.8),
            (0.0, 22.0, 6.5, 2.4, 3.8),
            (-24.0, 0.0, 2.4, 6.5, 3.8),
            (24.0, 0.0, 2.4, 6.5, 3.8),
            (-8.0, 0.0, 2.2, 2.2, 7.2),
            (8.0, 0.0, 2.2, 2.2, 7.2),
        ];
        self.pillars = spots
            .into_iter()
            .map(|(x, z, w, d, h)| Pillar { x, z, w, d, h })
            .collect();
    }

    pub fn reset_run(&mut self) {
        self.phase = 1;
        self.wave = 0;
        self.score = 0;
        self.combo = 0;
        self.combo_t = 0.0;
        self.player.x = 0.0;
        self.player.z = 0.0;
        self.player.vx = 0.0;
        self.player.vz = 0.0;
        self.player.yaw = 0.0;
        self.player.hp = self.player.max_hp;
        self.player.boost = 1.0;
        self.player.dash_cd = 0.0;
        self.player.fire_cd = 0.0;
        self.player.shield = 0.0;
        self.player.rapid = 0.0;
        self.player.alive = true;
        self.player.invuln = 1.2;
        self.enemies.clear();
        self.shots.clear();
        self.pickups.clear();
        self.fx.clear();
        self.begin_wave();
    }

    fn begin_wave(&mut self) {
        self.wave += 1;
        self.spawn_left = 5 + self.wave * 2;
        self.spawn_cd = 0.4;
        self.wave_delay = 0.0;
        self.phase = 1;
    }

    pub fn step(&mut self, input: Input, stick_live: bool) {
        self.tick += 1;
        self.fx.clear();

        let start_edge = input.start && !self.start_held;
        self.start_held = input.start;

        if self.phase == 0 || self.phase == 3 {
            if start_edge {
                self.reset_run();
            }
            self.snapshot_idle();
            return;
        }

        if self.phase == 2 {
            self.wave_delay -= DT;
            self.drift_player(input);
            if self.wave_delay <= 0.0 {
                self.begin_wave();
            }
            let _ = stick_live;
            return;
        }

        self.update_player(input);
        self.update_shots();
        self.update_enemies();
        self.update_pickups();
        self.spawn_logic();
        self.collide();

        if self.combo_t > 0.0 {
            self.combo_t -= DT;
            if self.combo_t <= 0.0 {
                self.combo = 0;
            }
        }

        if !self.player.alive {
            self.phase = 3;
            if self.score > self.best {
                self.best = self.score;
            }
        } else if self.spawn_left == 0 && self.enemies.is_empty() {
            self.phase = 2;
            self.wave_delay = 2.2;
            self.score += 150 * self.wave;
        }
    }

    fn snapshot_idle(&mut self) {
        self.player.yaw += DT * 0.35;
    }

    fn drift_player(&mut self, input: Input) {
        self.update_player_motion(input, false);
    }

    fn update_player(&mut self, input: Input) {
        if !self.player.alive {
            return;
        }
        self.player.invuln = (self.player.invuln - DT).max(0.0);
        self.player.dash_cd = (self.player.dash_cd - DT).max(0.0);
        self.player.fire_cd = (self.player.fire_cd - DT).max(0.0);
        self.player.shield = (self.player.shield - DT).max(0.0);
        self.player.rapid = (self.player.rapid - DT).max(0.0);

        self.update_player_motion(input, true);

        let aim_mag = (input.rx * input.rx + input.ry * input.ry).sqrt();
        if aim_mag > 0.22 {
            self.player.yaw = input.rx.atan2(-input.ry);
        } else {
            let spd = (self.player.vx * self.player.vx + self.player.vz * self.player.vz).sqrt();
            if spd > 1.4 {
                self.player.yaw = self.player.vx.atan2(-self.player.vz);
            }
        }

        let want_fire = input.fire || aim_mag > 0.42;
        if want_fire && self.player.fire_cd <= 0.0 {
            let yaw = self.player.yaw;
            let (sx, sz) = (yaw.sin(), -yaw.cos());
            let id = self.id();
            self.shots.push(Shot {
                id,
                x: self.player.x + sx * 1.6,
                z: self.player.z + sz * 1.6,
                vx: sx * 46.0 + self.player.vx * 0.25,
                vz: sz * 46.0 + self.player.vz * 0.25,
                yaw,
                life: 1.15,
                friendly: true,
                dmg: 14.0,
            });
            self.player.fire_cd = if self.player.rapid > 0.0 { 0.07 } else { 0.13 };
            self.fx.push(FxSnap {
                kind: 1,
                x: self.player.x + sx * 1.8,
                z: self.player.z + sz * 1.8,
            });
        }
    }

    fn update_player_motion(&mut self, input: Input, combat: bool) {
        let mut mx = input.lx.clamp(-1.0, 1.0);
        let mut mz = -input.ly.clamp(-1.0, 1.0);
        let mag = (mx * mx + mz * mz).sqrt();
        if mag > 1.0 {
            mx /= mag;
            mz /= mag;
        }

        let boosting = combat && input.boost && self.player.boost > 0.02 && mag > 0.15;
        if boosting {
            self.player.boost = (self.player.boost - DT * 0.55).max(0.0);
        } else {
            self.player.boost = (self.player.boost + DT * 0.28).min(1.0);
        }

        let accel = if boosting { 78.0 } else { 52.0 };
        let max_spd = if boosting { 28.0 } else { 17.5 };
        self.player.vx += mx * accel * DT;
        self.player.vz += mz * accel * DT;

        if combat && input.dash && !self.player.dash_held && self.player.dash_cd <= 0.0 {
            let (dx, dz) = if mag > 0.2 {
                (mx, mz)
            } else {
                (self.player.yaw.sin(), -self.player.yaw.cos())
            };
            self.player.vx = dx * 38.0;
            self.player.vz = dz * 38.0;
            self.player.dash_cd = 1.15;
            self.player.invuln = self.player.invuln.max(0.2);
            self.fx.push(FxSnap {
                kind: 3,
                x: self.player.x,
                z: self.player.z,
            });
        }
        self.player.dash_held = input.dash;

        let damp = if mag > 0.08 { 3.4 } else { 7.2 };
        self.player.vx *= (1.0 - damp * DT).max(0.0);
        self.player.vz *= (1.0 - damp * DT).max(0.0);

        let spd = (self.player.vx * self.player.vx + self.player.vz * self.player.vz).sqrt();
        if spd > max_spd {
            self.player.vx *= max_spd / spd;
            self.player.vz *= max_spd / spd;
        }

        self.player.x += self.player.vx * DT;
        self.player.z += self.player.vz * DT;
        resolve_world(
            &mut self.player.x,
            &mut self.player.z,
            &mut self.player.vx,
            &mut self.player.vz,
            PLAYER_R,
            &self.pillars,
        );
    }

    fn spawn_logic(&mut self) {
        if self.spawn_left == 0 {
            return;
        }
        self.spawn_cd -= DT;
        if self.spawn_cd > 0.0 {
            return;
        }
        self.spawn_cd = (0.85 - self.wave as f32 * 0.04).max(0.28);
        self.spawn_left -= 1;

        let edge = (self.rand() * 4.0) as i32;
        let t = self.rand() * 2.0 - 1.0;
        let (x, z) = match edge {
            0 => (t * (ARENA - 3.0), -ARENA + 2.5),
            1 => (t * (ARENA - 3.0), ARENA - 2.5),
            2 => (-ARENA + 2.5, t * (ARENA - 3.0)),
            _ => (ARENA - 2.5, t * (ARENA - 3.0)),
        };
        let roll = self.rand();
        let kind = if self.wave >= 4 && roll > 0.82 {
            2
        } else if self.wave >= 2 && roll > 0.58 {
            1
        } else {
            0
        };
        let (hp, _) = match kind {
            1 => (28.0, 0.0),
            2 => (70.0, 0.0),
            _ => (18.0, 0.0),
        };
        let id = self.id();
        let fire_cd = 0.6 + self.rand();
        self.enemies.push(Enemy {
            id,
            kind,
            x,
            z,
            vx: 0.0,
            vz: 0.0,
            yaw: 0.0,
            hp,
            max_hp: hp,
            fire_cd,
            touch_cd: 0.0,
        });
        self.fx.push(FxSnap { kind: 4, x, z });
    }

    fn update_enemies(&mut self) {
        let px = self.player.x;
        let pz = self.player.z;
        let wave = self.wave;
        let mut spawned: Vec<Shot> = Vec::new();

        for e in &mut self.enemies {
            e.touch_cd = (e.touch_cd - DT).max(0.0);
            e.fire_cd = (e.fire_cd - DT).max(0.0);
            let dx = px - e.x;
            let dz = pz - e.z;
            let dist = (dx * dx + dz * dz).sqrt().max(0.001);
            e.yaw = dx.atan2(-dz);

            let (speed, prefer) = match e.kind {
                1 => (8.5 + wave as f32 * 0.25, 14.0),
                2 => (6.2 + wave as f32 * 0.15, 0.0),
                _ => (11.5 + wave as f32 * 0.35, 0.0),
            };

            let mut mx = dx / dist;
            let mut mz = dz / dist;
            if e.kind == 1 {
                if dist < prefer - 2.0 {
                    mx = -mx;
                    mz = -mz;
                } else if dist < prefer + 2.0 {
                    mx = -mz;
                    mz = dx / dist;
                }
            }
            e.vx += mx * speed * 3.2 * DT;
            e.vz += mz * speed * 3.2 * DT;
            e.vx *= 0.90;
            e.vz *= 0.90;
            let spd = (e.vx * e.vx + e.vz * e.vz).sqrt();
            if spd > speed {
                e.vx *= speed / spd;
                e.vz *= speed / spd;
            }
            e.x += e.vx * DT;
            e.z += e.vz * DT;
            let r = if e.kind == 2 { 1.7 } else { 1.05 };
            resolve_world(&mut e.x, &mut e.z, &mut e.vx, &mut e.vz, r, &self.pillars);

            if e.kind == 1 && e.fire_cd <= 0.0 && dist < 28.0 {
                e.fire_cd = (1.35 - wave as f32 * 0.04).max(0.7);
                let syaw = e.yaw;
                let (sx, sz) = (syaw.sin(), -syaw.cos());
                spawned.push(Shot {
                    id: 0,
                    x: e.x + sx * 1.3,
                    z: e.z + sz * 1.3,
                    vx: sx * 22.0,
                    vz: sz * 22.0,
                    yaw: syaw,
                    life: 2.2,
                    friendly: false,
                    dmg: 10.0,
                });
            }
        }

        for mut s in spawned {
            s.id = self.id();
            self.shots.push(s);
        }
    }

    fn update_shots(&mut self) {
        for s in &mut self.shots {
            s.x += s.vx * DT;
            s.z += s.vz * DT;
            s.life -= DT;
        }
        self.shots.retain(|s| {
            s.life > 0.0
                && s.x.abs() < ARENA + 2.0
                && s.z.abs() < ARENA + 2.0
                && !hit_pillar(s.x, s.z, 0.25, &self.pillars)
        });
    }

    fn update_pickups(&mut self) {
        for p in &mut self.pickups {
            p.life -= DT;
        }
        self.pickups.retain(|p| p.life > 0.0);
    }

    fn collide(&mut self) {
        let mut dead_shots = vec![false; self.shots.len()];
        let mut kills: Vec<(f32, f32, u8)> = Vec::new();

        for (si, shot) in self.shots.iter().enumerate() {
            if !shot.friendly {
                continue;
            }
            for e in &mut self.enemies {
                if e.hp <= 0.0 {
                    continue;
                }
                let r = if e.kind == 2 { 1.85 } else { 1.2 };
                if dist2(shot.x, shot.z, e.x, e.z) < r * r {
                    e.hp -= shot.dmg;
                    dead_shots[si] = true;
                    if e.hp <= 0.0 {
                        kills.push((e.x, e.z, e.kind));
                    }
                    break;
                }
            }
        }

        if self.player.alive {
            let px = self.player.x;
            let pz = self.player.z;
            let mut shot_dmg = 0.0;
            for (si, shot) in self.shots.iter().enumerate() {
                if shot.friendly || dead_shots[si] {
                    continue;
                }
                if dist2(shot.x, shot.z, px, pz) < 1.35 * 1.35 {
                    dead_shots[si] = true;
                    shot_dmg += shot.dmg;
                }
            }
            if shot_dmg > 0.0 {
                self.hurt(shot_dmg);
            }

            let mut touch_dmg = 0.0;
            let px = self.player.x;
            let pz = self.player.z;
            for e in &mut self.enemies {
                if e.hp <= 0.0 {
                    continue;
                }
                let r = if e.kind == 2 { 2.5 } else { 1.9 };
                if dist2(e.x, e.z, px, pz) < r * r && e.touch_cd <= 0.0 {
                    e.touch_cd = 0.7;
                    touch_dmg += if e.kind == 2 { 18.0 } else { 12.0 };
                    let dx = e.x - px;
                    let dz = e.z - pz;
                    let d = (dx * dx + dz * dz).sqrt().max(0.01);
                    e.vx += dx / d * 10.0;
                    e.vz += dz / d * 10.0;
                }
            }
            if touch_dmg > 0.0 {
                self.hurt(touch_dmg);
            }
        }

        let mut i = 0;
        self.shots.retain(|_| {
            let keep = !dead_shots[i];
            i += 1;
            keep
        });

        for (x, z, kind) in kills {
            self.combo += 1;
            self.combo_t = 2.4;
            let base = match kind {
                1 => 80,
                2 => 160,
                _ => 40,
            };
            self.score += base * self.combo.max(1);
            self.fx.push(FxSnap { kind: 2, x, z });
            if self.rand() < 0.38 {
                let roll = self.rand();
                let pk = if roll < 0.45 {
                    0
                } else if roll < 0.7 {
                    1
                } else if roll < 0.88 {
                    2
                } else {
                    3
                };
                let id = self.id();
                self.pickups.push(Pickup {
                    id,
                    kind: pk,
                    x,
                    z,
                    life: 9.0,
                });
            }
        }
        self.enemies.retain(|e| e.hp > 0.0);

        if self.player.alive {
            let mut taken = Vec::new();
            for p in &self.pickups {
                if dist2(p.x, p.z, self.player.x, self.player.z) < 2.1 * 2.1 {
                    taken.push(p.id);
                    match p.kind {
                        1 => self.player.hp = (self.player.hp + 28.0).min(self.player.max_hp),
                        2 => self.player.rapid = 7.0,
                        3 => self.player.shield = 6.0,
                        _ => self.score += 25 * self.combo.max(1),
                    }
                    self.fx.push(FxSnap {
                        kind: 5,
                        x: p.x,
                        z: p.z,
                    });
                }
            }
            if !taken.is_empty() {
                self.pickups.retain(|p| !taken.contains(&p.id));
            }
        }
    }

    fn hurt(&mut self, dmg: f32) {
        if !self.player.alive || self.player.invuln > 0.0 {
            return;
        }
        if self.player.shield > 0.0 {
            self.player.shield = (self.player.shield - 1.4).max(0.0);
            self.player.invuln = 0.25;
            self.fx.push(FxSnap {
                kind: 6,
                x: self.player.x,
                z: self.player.z,
            });
            return;
        }
        self.player.hp -= dmg;
        self.player.invuln = 0.55;
        self.combo = 0;
        self.fx.push(FxSnap {
            kind: 6,
            x: self.player.x,
            z: self.player.z,
        });
        if self.player.hp <= 0.0 {
            self.player.hp = 0.0;
            self.player.alive = false;
            self.fx.push(FxSnap {
                kind: 2,
                x: self.player.x,
                z: self.player.z,
            });
        }
    }

    pub fn snapshot(&self, stick: bool) -> Snapshot {
        Snapshot {
            t: self.tick,
            phase: self.phase,
            wave: self.wave,
            score: self.score,
            combo: self.combo,
            best: self.best,
            stick,
            player: PlayerSnap {
                x: self.player.x,
                z: self.player.z,
                yaw: self.player.yaw,
                hp: self.player.hp,
                max_hp: self.player.max_hp,
                boost: self.player.boost,
                dash_cd: self.player.dash_cd,
                shield: self.player.shield,
                rapid: self.player.rapid,
                alive: self.player.alive,
                invuln: self.player.invuln,
            },
            enemies: self
                .enemies
                .iter()
                .map(|e| EnemySnap {
                    id: e.id,
                    kind: e.kind,
                    x: e.x,
                    z: e.z,
                    yaw: e.yaw,
                    hp: e.hp,
                    max_hp: e.max_hp,
                })
                .collect(),
            shots: self
                .shots
                .iter()
                .map(|s| ShotSnap {
                    id: s.id,
                    x: s.x,
                    z: s.z,
                    yaw: s.yaw,
                    friendly: s.friendly,
                })
                .collect(),
            pickups: self
                .pickups
                .iter()
                .map(|p| PickupSnap {
                    id: p.id,
                    kind: p.kind,
                    x: p.x,
                    z: p.z,
                })
                .collect(),
            pillars: self
                .pillars
                .iter()
                .map(|p| PillarSnap {
                    x: p.x,
                    z: p.z,
                    w: p.w,
                    d: p.d,
                    h: p.h,
                })
                .collect(),
            fx: self.fx.clone(),
        }
    }
}

fn dist2(ax: f32, az: f32, bx: f32, bz: f32) -> f32 {
    let dx = ax - bx;
    let dz = az - bz;
    dx * dx + dz * dz
}

fn hit_pillar(x: f32, z: f32, r: f32, pillars: &[Pillar]) -> bool {
    pillars.iter().any(|p| {
        let hx = p.w * 0.5 + r;
        let hz = p.d * 0.5 + r;
        (x - p.x).abs() < hx && (z - p.z).abs() < hz
    })
}

fn resolve_world(x: &mut f32, z: &mut f32, vx: &mut f32, vz: &mut f32, r: f32, pillars: &[Pillar]) {
    let limit = ARENA - r;
    if *x < -limit {
        *x = -limit;
        *vx = vx.abs() * 0.2;
    } else if *x > limit {
        *x = limit;
        *vx = -vx.abs() * 0.2;
    }
    if *z < -limit {
        *z = -limit;
        *vz = vz.abs() * 0.2;
    } else if *z > limit {
        *z = limit;
        *vz = -vz.abs() * 0.2;
    }

    for p in pillars {
        let hx = p.w * 0.5 + r;
        let hz = p.d * 0.5 + r;
        let dx = *x - p.x;
        let dz = *z - p.z;
        if dx.abs() < hx && dz.abs() < hz {
            let ox = hx - dx.abs();
            let oz = hz - dz.abs();
            if ox < oz {
                *x = p.x + dx.signum() * hx;
                *vx *= -0.15;
            } else {
                *z = p.z + dz.signum() * hz;
                *vz *= -0.15;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn start_moves_to_play() {
        let mut g = Game::new();
        g.step(
            Input {
                start: true,
                ..Input::default()
            },
            false,
        );
        assert_eq!(g.phase, 1);
        assert_eq!(g.wave, 1);
    }

    #[test]
    fn player_stays_inside_arena() {
        let mut g = Game::new();
        g.reset_run();
        for _ in 0..240 {
            g.step(
                Input {
                    lx: 1.0,
                    ly: 1.0,
                    ..Input::default()
                },
                false,
            );
        }
        assert!(g.player.x.abs() <= ARENA);
        assert!(g.player.z.abs() <= ARENA);
    }
}

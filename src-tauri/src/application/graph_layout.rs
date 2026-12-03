use crate::domain::graph::{GraphLinkDto, GraphNodeDto, MemoryGraphDto};
use std::collections::HashMap;

const KINDS: [&str; 6] = ["note", "chat", "idea", "doc", "link", "voice"];

const TITLES: [&[&str]; 6] = [
    &[
        "Заметка: UI",
        "Не перегружать экран",
        "Список дел на неделю",
        "Мысль про онбординг",
        "Черновик формулировки",
    ],
    &[
        "Переписка о релизе",
        "Диалог с дизайном",
        "Созвон по API",
        "Тред про баги",
        "Чат о дедлайне",
    ],
    &[
        "Идея: бот для лидов",
        "Идея про таймлайн",
        "Фича: быстрый поиск",
        "Концепт памяти",
        "Идея локальных ключей",
    ],
    &[
        "Черновик ТЗ",
        "Спека провайдеров",
        "План первого релиза",
        "Заметки по архитектуре",
        "Описание экрана Ask",
    ],
    &[
        "Статья про embeddings",
        "Дока по Groq",
        "Материал о графах",
        "Ссылка на d3-force",
        "Референс Obsidian",
    ],
    &[
        "Голос: в дороге",
        "Голос: идея утром",
        "Голос: не забыть UI",
        "Голос: про связи",
        "Голос: заметка вечером",
    ],
];

struct Rng(u32);

impl Rng {
    fn next_f32(&mut self) -> f32 {
        self.0 = self.0.wrapping_add(0x6d2b79f5);
        let mut t = self.0;
        t = (t ^ t >> 15).wrapping_mul(1 | t);
        t ^= t.wrapping_add((t ^ t >> 7).wrapping_mul(61 | t));
        ((t ^ t >> 14) as f32) / 4294967296.0
    }
}

struct Body {
    id: i32,
    kind_idx: usize,
    title: String,
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    r: f32,
    degree: u32,
}

pub fn build_mock_memory_graph(count: u32) -> MemoryGraphDto {
    let count = count.clamp(50, 8000) as usize;
    let world = (1800.0 + (count as f32).sqrt() * 72.0).clamp(1800.0, 8200.0);
    let mid = world * 0.5;
    let mut rng = Rng(12042);

    let mut bodies = Vec::with_capacity(count + 1);
    bodies.push(Body {
        id: -1,
        kind_idx: 1,
        title: "Память".into(),
        x: mid,
        y: mid,
        vx: 0.0,
        vy: 0.0,
        r: 12.0,
        degree: 0,
    });

    for i in 0..count {
        let kind_idx = i % KINDS.len();
        let pool = TITLES[kind_idx];
        let angle = rng.next_f32() * std::f32::consts::TAU;
        let dist = 180.0 + rng.next_f32() * (world * 0.42);
        bodies.push(Body {
            id: i as i32,
            kind_idx,
            title: pool[i % pool.len()].into(),
            x: mid + angle.cos() * dist,
            y: mid + angle.sin() * dist,
            vx: 0.0,
            vy: 0.0,
            r: 3.4,
            degree: 0,
        });
    }

    let mut links: Vec<(i32, i32)> = Vec::new();
    let mut degree = HashMap::<i32, u32>::new();
    let mut bump = |id: i32| {
        *degree.entry(id).or_insert(0) += 1;
    };

    for i in 0..count {
        let id = i as i32;
        if rng.next_f32() > 0.68 {
            links.push((-1, id));
            bump(-1);
            bump(id);
        }
        if rng.next_f32() > 0.86 {
            let j = (rng.next_f32() * count as f32).floor() as i32;
            if j != id {
                links.push((id, j));
                bump(id);
                bump(j);
            }
        }
        if rng.next_f32() > 0.95 {
            let step = 1 + (rng.next_f32() * 6.0) as i32;
            let j = (id + step) % count as i32;
            if j != id {
                links.push((id, j));
                bump(id);
                bump(j);
            }
        }
    }

    let mut max_degree = 1u32;
    for body in &mut bodies {
        let d = *degree.get(&body.id).unwrap_or(&0);
        body.degree = d;
        if body.id >= 0 {
            max_degree = max_degree.max(d);
        }
    }
    for body in &mut bodies {
        if body.id < 0 {
            body.r = 12.0;
        } else {
            let t = (body.degree as f32 / max_degree as f32).sqrt();
            body.r = 2.6 + t * 4.8;
        }
    }

    let iterations = if count > 3000 {
        70
    } else if count > 1200 {
        85
    } else {
        100
    };
    relax(&mut bodies, &links, mid, world, iterations);

    let nodes = bodies
        .into_iter()
        .map(|b| GraphNodeDto {
            id: b.id,
            kind: KINDS[b.kind_idx].into(),
            title: b.title,
            x: b.x,
            y: b.y,
            r: b.r,
            degree: b.degree,
        })
        .collect();

    let links = links
        .into_iter()
        .enumerate()
        .map(|(i, (source, target))| GraphLinkDto {
            id: format!("l-{i}"),
            source,
            target,
        })
        .collect();

    MemoryGraphDto {
        nodes,
        links,
        world,
    }
}

fn relax(bodies: &mut [Body], links: &[(i32, i32)], mid: f32, world: f32, iterations: usize) {
    let n = bodies.len();
    if n == 0 {
        return;
    }

    let mut index = HashMap::<i32, usize>::with_capacity(n);
    for (i, body) in bodies.iter().enumerate() {
        index.insert(body.id, i);
    }

    let cell = (60.0 + world / 48.0).clamp(56.0, 110.0);
    let link_dist = 210.0;
    let charge = -190.0;
    let center_pull = 0.004;

    for iter in 0..iterations {
        let alpha = 1.0 - iter as f32 / iterations as f32;
        let mut fx = vec![0.0f32; n];
        let mut fy = vec![0.0f32; n];

        for &(a_id, b_id) in links {
            let Some(&ia) = index.get(&a_id) else { continue };
            let Some(&ib) = index.get(&b_id) else { continue };
            let dx = bodies[ib].x - bodies[ia].x;
            let dy = bodies[ib].y - bodies[ia].y;
            let dist = (dx * dx + dy * dy).sqrt().max(1.0);
            let force = (dist - link_dist) * 0.024 * alpha;
            let fxv = dx / dist * force;
            let fyv = dy / dist * force;
            fx[ia] += fxv;
            fy[ia] += fyv;
            fx[ib] -= fxv;
            fy[ib] -= fyv;
        }

        let mut grid: HashMap<(i32, i32), Vec<usize>> = HashMap::new();
        for (i, body) in bodies.iter().enumerate() {
            let cx = (body.x / cell).floor() as i32;
            let cy = (body.y / cell).floor() as i32;
            grid.entry((cx, cy)).or_default().push(i);
        }

        for (i, body) in bodies.iter().enumerate() {
            let cx = (body.x / cell).floor() as i32;
            let cy = (body.y / cell).floor() as i32;
            for ox in -1..=1 {
                for oy in -1..=1 {
                    let Some(bucket) = grid.get(&(cx + ox, cy + oy)) else {
                        continue;
                    };
                    for &j in bucket {
                        if j <= i {
                            continue;
                        }
                        let dx = bodies[j].x - body.x;
                        let dy = bodies[j].y - body.y;
                        let dist2 = dx * dx + dy * dy;
                        if dist2 > cell * cell * 4.0 || dist2 < 0.01 {
                            continue;
                        }
                        let dist = dist2.sqrt();
                        let min_dist = bodies[i].r + bodies[j].r + 40.0;
                        let mut force = charge * alpha / dist2;
                        if dist < min_dist {
                            force -= (min_dist - dist) * 1.05;
                        }
                        let fxv = dx / dist * force;
                        let fyv = dy / dist * force;
                        fx[i] += fxv;
                        fy[i] += fyv;
                        fx[j] -= fxv;
                        fy[j] -= fyv;
                    }
                }
            }
        }

        for (i, body) in bodies.iter_mut().enumerate() {
            if body.id < 0 {
                body.x = mid;
                body.y = mid;
                body.vx = 0.0;
                body.vy = 0.0;
                continue;
            }
            fx[i] += (mid - body.x) * center_pull;
            fy[i] += (mid - body.y) * center_pull;
            body.vx = (body.vx + fx[i]) * 0.62;
            body.vy = (body.vy + fy[i]) * 0.62;
            body.x = (body.x + body.vx).clamp(40.0, world - 40.0);
            body.y = (body.y + body.vy).clamp(40.0, world - 40.0);
        }
    }
}

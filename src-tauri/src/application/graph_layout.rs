use crate::domain::graph::{GraphLinkDto, GraphNodeDto, GraphQuery, MemoryGraphDto};
use std::collections::{HashMap, HashSet, VecDeque};

const KINDS: [&str; 7] = ["note", "chat", "idea", "doc", "link", "voice", "photo"];
const CLUSTER_BASE: i32 = -100;
const POOL_DEFAULT: u32 = 30_000;
const POOL_MAX: u32 = 30_000;
const NETWORK_DEFAULT: u32 = 1_500;
const LOCAL_SOFT_CAP: usize = 3_000;

const TITLES: [&[&str]; 7] = [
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
    &[
        "IMG_2048",
        "sunset.jpg",
        "Отпуск 2024",
        "Скрин UI",
        "Папка: Камера",
    ],
];

const CLUSTER_TITLES: [&str; 7] = [
    "Заметки",
    "Чаты",
    "Идеи",
    "Документы",
    "Ссылки",
    "Голос",
    "Фото",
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
    cluster: bool,
    count: u32,
}

pub fn build_mock_memory_graph(count: u32) -> MemoryGraphDto {
    build_memory_graph(&GraphQuery {
        mode: "network".into(),
        kinds: None,
        limit: Some(count),
        focus_kind: None,
        focus_id: None,
        depth: None,
        pool: Some(count.max(50).min(POOL_MAX)),
    })
}

pub fn build_memory_graph(query: &GraphQuery) -> MemoryGraphDto {
    let pool = query.pool.unwrap_or(POOL_DEFAULT).clamp(50, POOL_MAX);
    let kinds = resolve_kinds(query.kinds.as_ref());
    let focus_kind = query
        .focus_kind
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty() && KINDS.contains(s));

    match query.mode.as_str() {
        "local" => {
            let depth = query.depth.unwrap_or(1).clamp(1, 3);
            let working = build_network_raw(pool, pool, &kinds, None);
            filter_local(working, query.focus_id, depth, pool)
        }
        "network" => {
            let limit = query.limit.unwrap_or(NETWORK_DEFAULT).clamp(40, pool);
            let (bodies, links, world) = build_network_raw(pool, limit, &kinds, focus_kind);
            let iterations = layout_iterations(bodies.len());
            let mid = world * 0.5;
            let mut bodies = bodies;
            relax(&mut bodies, &links, mid, world, iterations);
            finish(bodies, links, world, "network", pool)
        }
        _ => build_overview(pool, &kinds),
    }
}

fn resolve_kinds(kinds: Option<&Vec<String>>) -> Vec<usize> {
    let mut out = Vec::new();
    if let Some(list) = kinds {
        for name in list {
            if let Some(idx) = KINDS.iter().position(|k| *k == name.as_str()) {
                if !out.contains(&idx) {
                    out.push(idx);
                }
            }
        }
    }
    if out.is_empty() {
        out.extend(0..KINDS.len());
    }
    out
}

fn cluster_id(kind_idx: usize) -> i32 {
    CLUSTER_BASE - kind_idx as i32
}

fn layout_iterations(n: usize) -> usize {
    if n > 15_000 {
        18
    } else if n > 8_000 {
        24
    } else if n > 3_000 {
        36
    } else if n > 1_000 {
        55
    } else if n > 400 {
        75
    } else {
        95
    }
}

fn build_overview(pool: u32, kinds: &[usize]) -> MemoryGraphDto {
    let world = 2200.0;
    let mid = world * 0.5;
    let mut rng = Rng(12042);
    let mut counts = vec![0u32; KINDS.len()];
    for i in 0..pool {
        let kind_idx = (i as usize) % KINDS.len();
        counts[kind_idx] += 1;
    }

    let mut bodies = Vec::new();
    bodies.push(Body {
        id: -1,
        kind_idx: 1,
        title: "Память".into(),
        x: mid,
        y: mid,
        vx: 0.0,
        vy: 0.0,
        r: 14.0,
        degree: 0,
        cluster: false,
        count: pool,
    });

    let mut links: Vec<(i32, i32)> = Vec::new();
    let active: Vec<usize> = kinds
        .iter()
        .copied()
        .filter(|idx| counts[*idx] > 0)
        .collect();

    for (i, &kind_idx) in active.iter().enumerate() {
        let angle = (i as f32 / active.len().max(1) as f32) * std::f32::consts::TAU
            + rng.next_f32() * 0.2;
        let dist = 320.0 + rng.next_f32() * 80.0;
        let count = counts[kind_idx];
        let t = (count as f32 / pool.max(1) as f32).sqrt();
        bodies.push(Body {
            id: cluster_id(kind_idx),
            kind_idx,
            title: CLUSTER_TITLES[kind_idx].into(),
            x: mid + angle.cos() * dist,
            y: mid + angle.sin() * dist,
            vx: 0.0,
            vy: 0.0,
            r: 10.0 + t * 16.0,
            degree: 0,
            cluster: true,
            count,
        });
        links.push((-1, cluster_id(kind_idx)));
    }

    for i in 0..active.len() {
        for j in (i + 1)..active.len() {
            if rng.next_f32() > 0.45 {
                links.push((cluster_id(active[i]), cluster_id(active[j])));
            }
        }
    }

    apply_degrees(&mut bodies, &links);
    relax(&mut bodies, &links, mid, world, 70);
    finish(bodies, links, world, "overview", pool)
}

fn build_network_raw(
    pool: u32,
    limit: u32,
    kinds: &[usize],
    focus: Option<&str>,
) -> (Vec<Body>, Vec<(i32, i32)>, f32) {
    let kind_set: HashSet<usize> = if let Some(name) = focus {
        KINDS
            .iter()
            .position(|k| *k == name)
            .into_iter()
            .collect()
    } else {
        kinds.iter().copied().collect()
    };

    let candidates: Vec<usize> = (0..pool as usize)
        .filter(|i| kind_set.contains(&(*i % KINDS.len())))
        .collect();
    let take = (limit as usize).min(candidates.len().max(1));
    let selected = &candidates[..take];
    let world = (1600.0 + (take as f32).sqrt() * 72.0).clamp(1600.0, 12_000.0);
    let mid = world * 0.5;
    let mut rng = Rng(12042 + take as u32);

    let mut bodies = Vec::with_capacity(take + 1);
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
        cluster: false,
        count: pool,
    });

    let mut id_set = HashSet::new();
    id_set.insert(-1);
    for &i in selected {
        let kind_idx = i % KINDS.len();
        let pool_titles = TITLES[kind_idx];
        let angle = rng.next_f32() * std::f32::consts::TAU;
        let dist = 160.0 + rng.next_f32() * (world * 0.4);
        let id = i as i32;
        id_set.insert(id);
        bodies.push(Body {
            id,
            kind_idx,
            title: pool_titles[i % pool_titles.len()].into(),
            x: mid + angle.cos() * dist,
            y: mid + angle.sin() * dist,
            vx: 0.0,
            vy: 0.0,
            r: 3.4,
            degree: 0,
            cluster: false,
            count: 1,
        });
    }

    let link_core_p = if take > 8_000 {
        0.78
    } else if take > 3_000 {
        0.7
    } else {
        0.62
    };
    let link_peer_p = if take > 8_000 {
        0.88
    } else if take > 3_000 {
        0.84
    } else {
        0.78
    };

    let mut links: Vec<(i32, i32)> = Vec::new();
    let bump = |map: &mut HashMap<i32, u32>, id: i32| {
        *map.entry(id).or_insert(0) += 1;
    };
    let mut degree = HashMap::<i32, u32>::new();

    for &i in selected {
        let id = i as i32;
        if rng.next_f32() > link_core_p {
            links.push((-1, id));
            bump(&mut degree, -1);
            bump(&mut degree, id);
        }
        if selected.len() > 1 && rng.next_f32() > link_peer_p {
            let j = selected[(rng.next_f32() * selected.len() as f32).floor() as usize] as i32;
            if j != id && id_set.contains(&j) {
                links.push((id, j));
                bump(&mut degree, id);
                bump(&mut degree, j);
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
        if body.id == -1 {
            body.r = 12.0;
        } else {
            let t = (body.degree as f32 / max_degree as f32).sqrt();
            body.r = 2.6 + t * 4.8;
        }
    }

    (bodies, links, world)
}

fn filter_local(
    raw: (Vec<Body>, Vec<(i32, i32)>, f32),
    focus_id: Option<i32>,
    depth: u32,
    pool: u32,
) -> MemoryGraphDto {
    let (bodies, links, world) = raw;
    let seed = focus_id
        .filter(|id| bodies.iter().any(|b| b.id == *id && b.id >= 0))
        .or_else(|| bodies.iter().find(|b| b.id >= 0).map(|b| b.id))
        .unwrap_or(0);

    let mut adj: HashMap<i32, Vec<i32>> = HashMap::new();
    for &(a, b) in &links {
        adj.entry(a).or_default().push(b);
        adj.entry(b).or_default().push(a);
    }

    let mut keep = HashSet::new();
    keep.insert(seed);
    keep.insert(-1);
    let mut queue = VecDeque::new();
    queue.push_back((seed, 0u32));
    while let Some((id, d)) = queue.pop_front() {
        if d >= depth {
            continue;
        }
        let Some(neis) = adj.get(&id) else { continue };
        for &n in neis {
            if n < 0 {
                continue;
            }
            if keep.insert(n) {
                if keep.len() >= LOCAL_SOFT_CAP {
                    break;
                }
                queue.push_back((n, d + 1));
            }
        }
        if keep.len() >= LOCAL_SOFT_CAP {
            break;
        }
    }

    let bodies: Vec<Body> = bodies.into_iter().filter(|b| keep.contains(&b.id)).collect();
    let links: Vec<(i32, i32)> = links
        .into_iter()
        .filter(|(a, b)| keep.contains(a) && keep.contains(b))
        .collect();

    let mid = world * 0.5;
    let mut bodies = bodies;
    apply_degrees(&mut bodies, &links);
    let iterations = layout_iterations(bodies.len());
    relax(&mut bodies, &links, mid, world, iterations);
    finish(bodies, links, world, "local", pool)
}

fn apply_degrees(bodies: &mut [Body], links: &[(i32, i32)]) {
    let mut degree = HashMap::<i32, u32>::new();
    for &(a, b) in links {
        *degree.entry(a).or_insert(0) += 1;
        *degree.entry(b).or_insert(0) += 1;
    }
    for body in bodies {
        body.degree = *degree.get(&body.id).unwrap_or(&0);
    }
}

fn finish(
    bodies: Vec<Body>,
    links: Vec<(i32, i32)>,
    world: f32,
    mode: &str,
    total: u32,
) -> MemoryGraphDto {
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
            cluster: b.cluster,
            count: b.count,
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
        mode: mode.into(),
        total,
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

    let cell = (60.0 + world / 48.0).clamp(56.0, 140.0);
    let link_dist = if n > 8_000 { 150.0 } else { 210.0 };
    let charge = if n > 8_000 { -120.0 } else { -190.0 };
    let center_pull = if n > 8_000 { 0.0025 } else { 0.004 };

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
            if body.id == -1 {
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

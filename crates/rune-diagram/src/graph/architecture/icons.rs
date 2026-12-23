//! Icons for services and groups, drawn as strokes on a 24-unit square: Mermaid's five, and the
//! ones agents ask for by name most.

use crate::canvas::{arc, contains_polygon, dist, ellipse, rounded_rect};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Icon {
    Cloud,
    Database,
    Disk,
    Internet,
    Server,
    User,
    Phone,
    Desktop,
    Queue,
    Lock,
    Function,
    Bucket,
    Container,
    Gateway,
    Mail,
    Chart,
    Search,
    Gear,
}

use Icon as I;

/// A line and whether it closes.
pub(super) type Stroke = (Vec<[f32; 2]>, bool);

impl Icon {
    /// The icon `name` stands for: a plain word, or an icon pack's name (`logos:aws-s3`) by the
    /// last of its words that means something here.
    pub(super) fn named(name: &str) -> Option<Self> {
        let name = name.rsplit(':').next().unwrap_or(name).to_ascii_lowercase();
        name.split(|c: char| !c.is_alphanumeric()).rev().find_map(Self::word)
    }

    fn word(word: &str) -> Option<Self> {
        Some(match word {
            "cloud" => I::Cloud,
            "database" | "databases" | "db" | "sql" | "postgres" | "postgresql" | "mysql" | "mariadb" | "sqlite" | "mongodb" | "mongo" | "redis" | "cache" | "elasticache"
            | "dynamodb" | "aurora" | "rds" | "cassandra" | "snowflake" | "bigquery" | "redshift" | "clickhouse" | "supabase" | "firestore" | "warehouse" => I::Database,
            "disk" | "disks" | "drive" | "harddisk" | "hdd" | "ssd" | "volume" | "ebs" | "efs" => I::Disk,
            "internet" | "globe" | "web" | "www" | "website" | "browser" | "earth" | "world" | "network" | "cdn" | "cloudfront" | "dns" | "route53" => I::Internet,
            "server" | "servers" | "ec2" | "host" | "backend" | "compute" | "vm" | "nginx" => I::Server,
            "user" | "users" | "person" | "people" | "account" | "customer" | "client" | "actor" | "team" => I::User,
            "mobile" | "phone" | "smartphone" | "cellphone" | "iphone" | "ios" | "android" => I::Phone,
            "desktop" | "laptop" | "computer" | "pc" | "workstation" | "frontend" => I::Desktop,
            "queue" | "queues" | "sqs" | "sns" | "kafka" | "rabbitmq" | "nats" | "pubsub" | "stream" | "kinesis" | "eventbridge" | "bus" => I::Queue,
            "lock" | "auth" | "security" | "shield" | "key" | "cognito" | "iam" | "vault" | "secret" | "secrets" | "firewall" => I::Lock,
            "function" | "functions" | "lambda" | "worker" | "workers" => I::Function,
            "storage" | "bucket" | "buckets" | "s3" | "r2" | "gcs" | "blob" | "glacier" => I::Bucket,
            "container" | "containers" | "docker" | "kubernetes" | "k8s" | "pod" | "ecs" | "eks" | "gke" | "fargate" | "package" | "box" => I::Container,
            "api" | "gateway" | "router" | "proxy" | "balancer" | "loadbalancer" | "elb" | "alb" | "ingress" => I::Gateway,
            "mail" | "email" | "envelope" | "ses" | "smtp" => I::Mail,
            "monitor" | "monitoring" | "chart" | "metrics" | "analytics" | "dashboard" | "graph" | "cloudwatch" | "grafana" | "prometheus" | "datadog" => I::Chart,
            "search" | "elasticsearch" | "opensearch" | "algolia" | "magnify" => I::Search,
            "gear" | "gears" | "cog" | "cogs" | "settings" | "config" | "engine" => I::Gear,
            _ => return None,
        })
    }

    pub(super) fn strokes(self) -> Vec<Stroke> {
        let line = |p: &[[f32; 2]]| (p.to_vec(), false);
        let shut = |p: &[[f32; 2]]| (p.to_vec(), true);
        let slab = |x0, y0, x1, y1, r| (rounded_rect(x0, y0, x1, y1, r), true);
        let ring = |x, y, r| (ellipse([x, y], r, r), true);
        let dot = |x: f32, y| (vec![[x, y], [x + 0.01, y]], false);
        match self {
            I::Cloud => vec![(cloud(), true)],
            I::Database => {
                let rim = |y, from| (arc([12.0, y], 7.5, 2.75, from, from + 180.0, 16), false);
                let mut can = arc([12.0, 6.0], 7.5, 2.75, 180.0, 360.0, 16);
                can.extend(arc([12.0, 18.0], 7.5, 2.75, 0.0, 180.0, 16));
                vec![(can, true), rim(6.0, 0.0), rim(12.0, 0.0)]
            }
            I::Disk => vec![slab(5.0, 3.0, 19.0, 21.0, 2.0), ring(12.0, 10.5, 4.25), dot(12.0, 10.5), line(&[[8.5, 18.0], [11.5, 18.0]])],
            I::Internet => vec![ring(12.0, 12.0, 9.0), (ellipse([12.0, 12.0], 4.0, 9.0), true), line(&[[3.0, 12.0], [21.0, 12.0]])],
            I::Server => {
                let mut out = Vec::new();
                for y in [4.0, 13.0] {
                    out.extend([slab(3.5, y, 20.5, y + 7.0, 1.75), dot(7.25, y + 3.5), line(&[[11.5, y + 3.5], [17.0, y + 3.5]])]);
                }
                out
            }
            I::User => vec![ring(12.0, 8.0, 4.0), (arc([12.0, 20.5], 7.5, 6.0, 180.0, 360.0, 20), false)],
            I::Phone => vec![slab(6.5, 2.5, 17.5, 21.5, 2.5), line(&[[10.75, 18.25], [13.25, 18.25]])],
            I::Desktop => vec![slab(3.0, 4.0, 21.0, 16.0, 2.0), line(&[[12.0, 16.0], [12.0, 20.0]]), line(&[[8.0, 20.0], [16.0, 20.0]])],
            I::Queue => vec![slab(2.5, 7.0, 21.5, 17.0, 2.0), line(&[[8.0, 7.0], [8.0, 17.0]]), line(&[[12.0, 7.0], [12.0, 17.0]]), line(&[[16.0, 7.0], [16.0, 17.0]])],
            I::Lock => {
                let mut shackle = vec![[8.0, 10.5]];
                shackle.extend(arc([12.0, 7.25], 4.0, 4.0, 180.0, 360.0, 16));
                shackle.push([16.0, 10.5]);
                vec![slab(5.0, 10.5, 19.0, 20.5, 2.0), (shackle, false), line(&[[12.0, 14.5], [12.0, 16.5]])]
            }
            I::Function => vec![line(&[[6.5, 4.5], [9.0, 4.5], [17.5, 19.5]]), line(&[[11.4, 8.8], [6.0, 19.5]])],
            I::Bucket => {
                let mut pail = vec![[4.5, 6.0], [6.75, 18.75]];
                pail.extend(arc([12.0, 18.75], 5.25, 2.0, 180.0, 0.0, 16));
                pail.push([19.5, 6.0]);
                vec![(ellipse([12.0, 6.0], 7.5, 2.5), true), (pail, false)]
            }
            I::Container => vec![
                shut(&[[12.0, 3.0], [20.0, 7.5], [20.0, 16.5], [12.0, 21.0], [4.0, 16.5], [4.0, 7.5]]),
                line(&[[4.0, 7.5], [12.0, 12.0], [20.0, 7.5]]),
                line(&[[12.0, 12.0], [12.0, 21.0]]),
            ],
            I::Gateway => vec![
                ring(5.5, 12.0, 2.5),
                ring(18.5, 5.5, 2.5),
                ring(18.5, 18.5, 2.5),
                line(&[[8.0, 12.0], [12.0, 12.0]]),
                line(&[[16.0, 5.5], [12.0, 5.5], [12.0, 18.5], [16.0, 18.5]]),
            ],
            I::Mail => vec![slab(3.0, 5.0, 21.0, 19.0, 2.0), line(&[[3.75, 6.75], [12.0, 13.0], [20.25, 6.75]])],
            I::Chart => vec![line(&[[4.0, 4.0], [4.0, 20.0], [20.0, 20.0]]), line(&[[7.5, 15.5], [11.0, 11.0], [14.5, 13.5], [19.5, 7.0]])],
            I::Search => vec![ring(10.5, 10.5, 6.5), line(&[[15.25, 15.25], [20.5, 20.5]])],
            I::Gear => vec![(gear(), true), ring(12.0, 12.0, 3.0)],
        }
    }
}

/// The outline of three round puffs on a flat base.
fn cloud() -> Vec<[f32; 2]> {
    let puffs = [([7.0, 14.5], 4.5), ([12.25, 10.75], 5.75), ([17.5, 15.25], 3.75)];
    let base = [[7.0, 10.0], [17.5, 13.0], [17.5, 19.0], [7.0, 19.0]];
    let mut out = Vec::new();
    for (i, (c, r)) in puffs.into_iter().enumerate() {
        let (from, to) = [(90.0, 330.0), (150.0, 420.0), (240.0, 450.0)][i];
        let others = puffs.into_iter().enumerate().filter(|o| o.0 != i);
        out.extend(arc(c, r, r, from, to, 48).into_iter().filter(|&p| !contains_polygon(&base, p) && others.clone().all(|(_, (c, r))| dist(c, p) >= r)));
    }
    out
}

fn gear() -> Vec<[f32; 2]> {
    const TEETH: usize = 8;
    (0..TEETH)
        .flat_map(|i| {
            [(-0.31, 6.75), (-0.2, 9.25), (0.2, 9.25), (0.31, 6.75)].map(|(turn, r): (f32, f32)| {
                let a = (i as f32 + turn) * std::f32::consts::TAU / TEETH as f32;
                [12.0 + r * a.cos(), 12.0 + r * a.sin()]
            })
        })
        .collect()
}

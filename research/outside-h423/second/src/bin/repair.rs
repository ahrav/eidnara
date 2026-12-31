//! Seat h423: one question behind D dead pointers that rank ahead of five live ones, with the host asking again behind
//! each Find that made it retire: the Finds, the host's own fetches and the `retire` lines that the one question costs.
use host_day::bridge::Bridge;
use host_day::host::Host;

fn main() {
    for dead in std::env::args()
        .skip(1)
        .map(|arg| arg.parse::<u64>().expect("a count of dead pointers"))
    {
        let mut bridge = Bridge::new(None);
        bridge.workspace("team-a");
        let mut host = Host::new("team-a", true);
        host.most_finds = u64::MAX;
        host.bind(&mut bridge, "bob");
        for n in 1..=dead + 5 {
            host.create(
                &mut bridge,
                &format!("p-{n:06}"),
                &format!("pile record {n}"),
                &[],
                &["bob"],
            );
        }
        for n in 1..=dead {
            host.purge_behind_the_hosts_back(&format!("p-{n:06}"));
        }
        let asked = host.ask(&mut bridge, "bob", "pile", 32, true);
        println!(
            "dead pointers ahead {dead}: one question shows {} of 5 behind {} Finds, {} fetches of the host's own and {} retire lines; notes {}",
            asked.shown.len(),
            asked.finds,
            asked.fetches,
            asked.retires,
            host.notes.len()
        );
    }
}

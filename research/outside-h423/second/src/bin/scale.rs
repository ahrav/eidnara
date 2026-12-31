//! Seat h423: the lines and gateways of a host with R readers and N records, each record open to each reader, counted
//! on the scripted provider through the bridge: the first hand-in of everything, one new record, one reader who leaves.
use host_day::bridge::Bridge;
use host_day::host::Host;

fn main() {
    let args: Vec<u64> = std::env::args()
        .skip(1)
        .map(|arg| arg.parse().expect("a number"))
        .collect();
    let (readers, records) = (args[0], args[1]);
    let mut bridge = Bridge::new(None);
    bridge.workspace("team-a");
    let mut host = Host::new("team-a", true);
    let names: Vec<String> = (1..=readers).map(|n| format!("reader-{n:03}")).collect();
    let all: Vec<&str> = names.iter().map(String::as_str).collect();
    let count = |bridge: &Bridge, word: &str| bridge.lines.get(word).copied().unwrap_or(0);
    for name in &all {
        host.bind(&mut bridge, name);
    }
    for n in 1..=records {
        host.create(
            &mut bridge,
            &format!("doc-{n:05}"),
            &format!("harbor record {n}"),
            &[],
            &all,
        );
    }
    let (binds, refers) = (count(&bridge, "bind"), count(&bridge, "refer"));
    host.create(&mut bridge, "doc-new", "harbor record new", &[], &all);
    let one_record = count(&bridge, "refer") - refers;
    host.leave(&mut bridge, all[0]);
    let retires = count(&bridge, "retire");
    println!(
        "readers {readers}, records {records}: first hand-in {binds} binds (gateways) and {refers} refer lines; one new record {one_record} refer lines on {readers} bindings; one reader leaves {retires} retire lines on that reader's binding; notes {}",
        host.notes.len()
    );
}

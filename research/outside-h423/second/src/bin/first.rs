//! Seat h423: the first result. One Bind, one `refer`, one Find that names the pair, one Read, one `retire`, one Find.
//! Each line is written as the contract's tables give it; the answers are printed as they came.
use host_day::bridge::Bridge;

fn main() {
    let mut bridge = Bridge::new(None);
    bridge.workspace("ws-h423");
    let bound = bridge.send(
        "g",
        r#"{"bind":{"request_id":"b-1","versions":[2],"workspace":"ws-h423","principal":"alice","host_session":"s-1","sources":["memory","host_references"],"operations":["find","read","write"]}}"#,
    );
    let handle = bound["handle"].as_str().expect("a handle").to_owned();
    let lines = [
        r#"{"write":{"request_id":"w-1","handle":"@H@","source":"host_references","write_id":"h423-first-refer","deadline_ms":1000,"refer":{"key":"doc-1","revision":7,"order":1,"fields":["harbor timetable","ops"]}}}"#,
        r#"{"find":{"request_id":"f-1","handle":"@H@","query":"harbor","sources":["host_references"],"limit":5,"deadline_ms":1000}}"#,
        r#"{"find":{"request_id":"f-2","handle":"@H@","query":"harbor","sources":["memory","host_references"],"limit":5,"deadline_ms":1000}}"#,
        r#"{"read":{"request_id":"r-1","handle":"@H@","source":"host_references","key":"doc-1","revision":7,"deadline_ms":1000}}"#,
        r#"{"write":{"request_id":"w-2","handle":"@H@","source":"host_references","write_id":"h423-first-retire","deadline_ms":1000,"retire":{"key":"doc-1","revision":7}}}"#,
        r#"{"find":{"request_id":"f-3","handle":"@H@","query":"harbor","sources":["host_references"],"limit":5,"deadline_ms":1000}}"#,
        r#"{"end":{"request_id":"e-1","handle":"@H@","source":"host_references"}}"#,
    ];
    for line in lines {
        bridge.send("g", &line.replace("@H@", &handle));
    }
    print!("{}", bridge.transcript_text());
}

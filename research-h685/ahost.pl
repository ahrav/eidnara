#!/usr/bin/perl
# ahost.pl: a small host of the portable contract, written from docs/portable-contract.md alone (seat h685).
# Part A is what the page asks of every host alike; part B is this host's own day.
use strict; use warnings;
use JSON::PP; use IPC::Open3; use IO::Select; use IO::Handle; use Symbol 'gensym';
use Time::HiRes qw(time sleep); use POSIX qw(:sys_wait_h); use Fcntl;

# ---------------------------------------------------------------- part A: every host alike
my $J = JSON::PP->new->utf8->canonical;          # one JSON object a line, UTF-8
my $LINE_BOUND = 16_777_216;                     # a line holds at most 16 MiB with its line feed
my $GRACE = 0.250;                               # the client's grace behind a deadline
my ($TR, %G, %ST, $STATE_FILE, @GATEWAY_CMD, $RID_N);
$RID_N = 0;

sub tr_line { my ($dir, $text) = @_; printf $TR "%.3f %s %s\n", time, $dir, $text if $TR; }   # the transcript

# A request id is never reused within one gateway process; it carries no handle, key or write_id.
sub rid { my ($p) = @_; return sprintf('%s-%d-%d', $p, $$, ++$RID_N); }

# 128 random bits from the operating system, for a write_id.
sub random_id { open my $r, '<', '/dev/urandom' or die "urandom: $!"; read($r, my $b, 16) == 16 or die; close $r; return unpack('H*', $b); }

sub state_load {
    %ST = (writes => {}, pairs => [], refs => {}, offers => {}, order => 0);
    return unless -s $STATE_FILE;
    open my $f, '<', $STATE_FILE or die "state: $!"; local $/; my $t = <$f>; close $f;
    %ST = %{ $J->decode($t) };
}
sub state_save {                                  # whole file, then a rename, then the directory is not synced: a host's own risk
    open my $f, '>', "$STATE_FILE.tmp" or die "state: $!"; print $f $J->encode(\%ST), "\n"; $f->flush; $f->sync; close $f;
    rename "$STATE_FILE.tmp", $STATE_FILE or die "state rename: $!";
}

sub gateway_start {
    my ($in, $out, $err) = (undef, undef, gensym);
    my $pid = open3($in, $out, $err, @GATEWAY_CMD);
    binmode $_ for $in, $out, $err;
    for my $h ($out, $err) { my $fl = fcntl($h, F_GETFL, 0); fcntl($h, F_SETFL, $fl | O_NONBLOCK); }
    $in->autoflush(1);
    %G = (pid => $pid, in => $in, out => $out, err => $err, obuf => '', ebuf => '', ended => 0, skipping => 0,
          pending => {}, answers => {}, log => [], handle => undef, version => undef, caps => {}, unsupported => {});
    tr_line('--', "gateway started pid $pid: @GATEWAY_CMD");
}

# Read what stands on the gateway's two streams for at most $wait seconds; answers go to $G{answers} by request id.
sub pump {
    my ($wait) = @_;
    return if $G{ended} == 2;
    my $sel = IO::Select->new(grep { defined } $G{out}, $G{err});
    for my $h ($sel->can_read($wait)) {
        my $is_out = defined $G{out} && $h == $G{out};
        my $n = sysread($h, my $chunk, 1 << 16);
        if (!defined $n) { next }                                     # EAGAIN
        if ($n == 0) {                                                # end of this stream
            if ($is_out) { take_line($G{obuf}) if length $G{obuf}; $G{obuf} = ''; $G{out} = undef; $G{ended} ||= 1; }
            else { $G{err} = undef; }
            next;
        }
        if ($is_out) {
            $G{obuf} .= $chunk;
            while ((my $i = index($G{obuf}, "\n")) >= 0) {
                my $line = substr($G{obuf}, 0, $i); substr($G{obuf}, 0, $i + 1) = '';
                if ($G{skipping}) { $G{skipping} = 0; next }          # the tail of a line over the bound
                take_line($line);
            }
            if (length($G{obuf}) >= $LINE_BOUND) { $G{obuf} = ''; $G{skipping} = 1; tr_line('!!', 'answer line over the bound discarded'); }
        } else {
            $G{ebuf} .= $chunk;
            while ((my $i = index($G{ebuf}, "\n")) >= 0) {
                my $line = substr($G{ebuf}, 0, $i); substr($G{ebuf}, 0, $i + 1) = '';
                push @{ $G{log} }, $line; tr_line('LG', $line);
            }
        }
    }
    if (!defined $G{out} && !defined $G{err} && $G{ended} < 2) {
        waitpid($G{pid}, 0); $G{status} = $? >> 8; $G{ended} = 2;
        tr_line('--', "gateway ended with status $G{status}");
    }
}

sub take_line {
    my ($line) = @_;
    tr_line('<<', $line);
    my $a = eval { $J->decode($line) };
    if (!$a || ref $a ne 'HASH') { tr_line('!!', 'undecodable line discarded'); return }
    my $id = $a->{request_id};
    if (!defined $id || ref $id || !exists $G{pending}{$id}) { tr_line('!!', 'answer with no pending request id discarded'); return }
    delete $G{pending}{$id}; $G{answers}{$id} = $a;
}

# One request, one answer. $wait is the client's own wait in seconds; at its end the caller gets undef,
# which is the client's own `unavailable` for a request with a deadline and "no answer" for a Bind.
sub call {
    my ($op, $body, $wait) = @_;
    my $id = $body->{request_id};
    if ($G{ended}) { tr_line('!!', "$op $id not sent: the gateway's output has ended"); return undef }
    my $line = $J->encode({ $op => $body });
    die "line over the bound" if length($line) + 1 > $LINE_BOUND;
    $G{pending}{$id} = 1;
    my $t0 = time;                                 # the client's clock starts when it hands the line to be written
    tr_line('>>', $line);
    { local $SIG{PIPE} = 'IGNORE'; my $ok = print { $G{in} } $line, "\n"; if (!$ok) { $G{ended} ||= 1 } }
    # test support, no part of a host: one gateway is killed behind one line, its answer unread
    if ($ENV{KILL_AFTER_SEND_ONCE}) { delete $ENV{KILL_AFTER_SEND_ONCE}; select(undef, undef, undef, 0.3); kill 'KILL', $G{pid}; tr_line('--', 'test: the gateway is killed 0.3 s behind this line, its answer unread'); $G{answers} = {}; $G{obuf} = ''; close $G{out}; $G{out} = undef; $G{ended} = 1; }#!/usr/bin/perl
    while (!exists $G{answers}{$id}) {
        my $left = $t0 + $wait - time;
        last if $left <= 0 || $G{ended};
        pump($left < 0.05 ? $left : 0.05);
    }
    pump(0) while $G{ended} == 1;                  # deliver every line the gateway wrote ahead of its end
    my $a = delete $G{answers}{$id};
    if (!$a) { delete $G{pending}{$id}; tr_line('!!', "$op $id: no answer within the client's wait; the client's own outcome") }
    return $a;
}
sub deadline_call { my ($op, $body) = @_; return call($op, $body, $body->{deadline_ms} / 1000 + $GRACE) // { request_id => $body->{request_id}, outcome => 'unavailable', own => 1 }; }

# Bind: offer versions, take a bound answer only at an offered version, read the capabilities with the open-answer rules.
sub bind_gateway {
    my (%b) = @_;
    my $a = call('bind', { request_id => rid('b'), %b }, 60);
    return { own => 'no_answer' } unless $a;
    return $a if defined $a->{refusal};
    return { own => 'version_not_offered', version => $a->{version} } unless grep { $_ == ($a->{version} // -1) } @{ $b{versions} };
    $G{handle} = $a->{handle}; $G{version} = $a->{version}; $G{bound} = \%b;
    for my $c (@{ $a->{capabilities} || [] }) {
        next unless ref $c eq 'HASH' && defined $c->{source} && ref $c->{operations} eq 'ARRAY';
        $G{caps}{ $c->{source} } = { ops => { map { $_ => 1 } grep { !ref } @{ $c->{operations} } }, candidates => $c->{candidates} ? 1 : 0,
                                     retention => $c->{retention} // 'durable' };
    }
    for my $u (@{ $a->{unsupported} || [] }) { $G{unsupported}{ $u->{operation} } = $u->{reason} if ref $u eq 'HASH' && defined $u->{operation} && defined $u->{reason}; }
    return $a;
}
# The client rule: a later operation is sent only where the version, the capability and the host's own Bind allow it.
sub may {
    my ($op, $source) = @_;
    return 0 unless defined $G{handle};
    my $listed = (grep { $_ eq $op } @{ $G{bound}{operations} }) && (grep { $_ eq $source } @{ $G{bound}{sources} });
    return 0 unless $listed && $G{caps}{$source} && $G{caps}{$source}{ops}{$op};
    return 1 if $op eq 'find' || $op eq 'read';
    return 0 unless $G{version} == 2;
    return 0 if $G{unsupported}{$op};
    return 1;
}

sub find {
    my (%f) = @_;
    my $body = { request_id => rid('f'), handle => $G{handle}, query => $f{query}, sources => $f{sources}, limit => 0 + ($f{limit} // 8),
                 deadline_ms => 0 + ($f{deadline_ms} // 5000) };
    $body->{candidates} = $f{candidates} if $f{candidates};
    my $a = deadline_call('find', $body);
    return $a if $a->{own} || defined $a->{refusal};
    # a found answer fits: at most limit results, the reports name the request's sources in order, no result of a denied or unavailable source
    my $fits = ref $a->{results} eq 'ARRAY' && ref $a->{sources} eq 'ARRAY' && @{ $a->{results} } <= $body->{limit}
        && join("\0", map { $_->{source} // '' } @{ $a->{sources} }) eq join("\0", @{ $f{sources} });
    my %word = $fits ? map { $_->{source} => $_->{outcome} } @{ $a->{sources} } : ();
    for my $r ($fits ? @{ $a->{results} } : ()) { $fits = 0 if !defined $word{ $r->{source} // '' } || $word{ $r->{source} } =~ /^(denied|unavailable)$/; }
    return $fits ? $a : { request_id => $body->{request_id}, outcome => 'unavailable', own => 1, unfit => 1 };
}

# Read, with `changed` followed at most three times; each follow is a Read of its own.
sub read_pair {
    my ($source, $key, $revision) = @_;
    my $a;
    for my $follow (0 .. 3) {
        $a = deadline_call('read', { request_id => rid('r'), handle => $G{handle}, source => $source, key => $key, revision => 0 + $revision, deadline_ms => 5000 });
        return $a unless ($a->{outcome} // '') eq 'changed';
        return { outcome => 'unavailable', own => 1, unfit => 1 } if $a->{key} eq $key && $a->{revision} == $revision;   # `changed` must name another pair
        ($key, $revision) = ($a->{key}, $a->{revision});
    }
    return { outcome => 'unavailable', own => 1, follows => 3 };
}

# A write of memory: its write_id is kept in the host's state ahead of the first send, with the data root it goes to,
# and the same write is sent again (new request id, same write_id and members) a bounded number of times behind `unavailable`.
sub write_memory {
    my ($name, $form, $members) = @_;
    my $w = $ST{writes}{$name} //= { write_id => random_id(), form => $form, members => $members, root => $ST{root}, settled => undef };
    state_save();
    my $a;
    for my $try (1 .. 3) {
        $a = deadline_call('write', { request_id => rid('w'), handle => $G{handle}, source => 'memory', write_id => $w->{write_id},
                                      deadline_ms => 5000, $w->{form} => $w->{members} });
        last unless ($a->{outcome} // '') eq 'unavailable';
        last if $G{ended};
    }
    my $word = $a->{outcome} // $a->{refusal};
    if ($word ne 'unavailable') { $w->{settled} = $word; $w->{key} = $a->{key}; $w->{revision} = $a->{revision}; state_save(); }
    return $a;
}

# A reference: the host keeps the last order of each key and what is owed, also across its own restarts.
sub ref_write {
    my ($form, $key) = @_;
    my $r = $ST{refs}{$key};
    my $members = $form eq 'refer' ? { key => $key, revision => 0 + $r->{revision}, order => 0 + $r->{order}, fields => $r->{fields} }
                                   : { key => $key, revision => 0 + $r->{revision}, order => 0 + $r->{order} };
    my $a;
    for my $try (1 .. 3) {
        $a = deadline_call('write', { request_id => rid('w'), handle => $G{handle}, source => 'host_references', write_id => random_id(),
                                      deadline_ms => 5000, $form => $members });
        last unless ($a->{outcome} // '') eq 'unavailable';
        last if $G{ended};
    }
    return $a;
}
sub refer {
    my ($key, $revision, $fields) = @_;
    $ST{refs}{$key} = { revision => $revision, order => ++$ST{order}, fields => $fields, refer => 'unknown', retire => undef }; state_save();
    my $a = ref_write('refer', $key);
    $ST{refs}{$key}{refer} = $a->{outcome} // $a->{refusal}; state_save();
    return $a;
}
sub retire_ref {
    my ($key) = @_;
    $ST{refs}{$key}{retire} = 'owed'; state_save();
    my $a = ref_write('retire', $key);
    my $word = $a->{outcome} // $a->{refusal};
    $ST{refs}{$key}{retire} = ($word eq 'written' || $word eq 'missing') ? 'settled' : "owed($word)"; state_save();
    return $a;
}

# Capture: an offer's parts are kept in the host's state until `accepted`; work is asked until `idle`.
sub capture { my ($form, $members) = @_; return deadline_call('capture', { request_id => rid('c'), handle => $G{handle}, deadline_ms => 5000, $form => $members }); }
sub offer {
    my ($name, $parts) = @_;
    $ST{offers}{$name} //= { parts => $parts, state => 'unknown' }; state_save();
    my $a;
    for my $try (1 .. 3) { $a = capture('offer', { parts => $ST{offers}{$name}{parts} }); last unless ($a->{outcome} // '') eq 'unavailable'; last if $G{ended}; }
    $ST{offers}{$name}{state} = $a->{outcome} // $a->{refusal}; state_save();
    return $a;
}

# The end of a gateway: close its input, read what it still wrote, take its status.
sub gateway_stop {
    return unless $G{pid};
    close $G{in} if $G{in}; $G{in} = undef;
    my $t = time; pump(0.1) while $G{ended} < 2 && time - $t < 5;
    if ($G{ended} < 2) { kill 'KILL', $G{pid}; waitpid($G{pid}, 0); $G{ended} = 2; $G{status} = 'killed'; tr_line('--', 'gateway killed by the host after 5 s'); }
    return $G{status};
}
# ---------------------------------------------------------------- end of part A

# ---------------------------------------------------------------- part B: this host's own day
sub row { my ($step, $sent, $a) = @_; my $t = ref $a ? $J->encode($a) : ($a // 'none'); $t = substr($t, 0, 900) . '…' if length($t) > 900; print "ROW\t$step\t$sent\t$t\n"; }
my %BIND = (workspace => $ENV{WORKSPACE} // 'harbor-office', principal => $ENV{PRINCIPAL} // 'ada', host_session => $ENV{HOST_SESSION} // 'desk-1',
            sources => [qw(memory host_records host_references)], operations => [qw(find read write capture infer)]);
my @VERSIONS = map { 0 + $_ } split /,/, ($ENV{VERSIONS} // '1,2');
my $FORCE = $ENV{FORCE} // 0;                      # send also what the client rule would hold back, to see what the build says

sub step_bind { my $a = bind_gateway(%BIND, versions => [@VERSIONS]); row('bind', "versions=[@VERSIONS]", $a); return defined $G{handle}; }

# The host's own model: a script. It reads the piece and writes the document that `system` asks for.
sub model {
    my ($w) = @_;
    return undef if ($ENV{MODEL} // 'none') eq 'none';
    # a scripted model: every user message is one lasting rule in the user's own words, quoted whole; nothing else is kept
    my $p = $J->decode($w->{prompt});
    my @d = map { { message_id => $_->{id}, memories => $_->{role} eq 'user' ? [{ category => 'PROJECT_RULES', content => $_->{text}, quote => $_->{text},
                   speaker => 'user', lifetime => 'lasting' }] : [] } } @{ $p->{messages} };
    return $J->encode({ version => 1, decisions => \@d });
}
sub step_work {
    my ($label) = @_;
    for my $n (1 .. 4) {
        my $a = capture('work', {});
        if (($a->{outcome} // '') ne 'work') { row("$label work $n", '{}', $a); last }
        row("$label work $n", '{}', { outcome => 'work', work_id => $a->{work_id}, lease_ms => $a->{lease_ms}, max_output_tokens => $a->{max_output_tokens},
                                       system_bytes => length($a->{system} // ''), prompt_bytes => length($a->{prompt} // '') });
        if ($ENV{WORK_DUMP}) { open my $d, '>', "$ENV{WORK_DUMP}.$n" or die; binmode $d, ':utf8'; print $d "=== system\n$a->{system}\n=== prompt\n$a->{prompt}\n"; close $d; }
        my $out = model($a);
        my $r = capture('result', { work_id => $a->{work_id}, defined $out ? (output => $out) : (outcome => 'cancelled') });
        row("$label result $n", defined $out ? 'output of ' . length($out) . ' bytes' : 'outcome=cancelled', $r);
        last unless defined $out;
    }
}

sub day {
    step_bind() or return;
    my ($key, $rev);
    # 1. write: a decision of this host's user
    if (may('write', 'memory') || $FORCE) {
        my $a = write_memory('decision-1', 'put', { content => { category => 'DECISION', summary => 'The harbor crane is painted blue, decided on Monday.',
                                                                   rationale => 'The paint shop had blue in stock.' } });
        row('put decision-1', 'category=DECISION', $a); ($key, $rev) = ($a->{key}, $a->{revision});
    } else { row('put decision-1', 'not sent', 'the client rule on write: version, capability or Bind does not allow it') }
    # 2. find and read it
    my $f = find(query => 'harbor crane', sources => ['memory'], limit => 8);
    row('find memory "harbor crane"', 'limit=8', $f);
    if (!defined $key && ref $f->{results} && @{ $f->{results} }) { ($key, $rev) = @{ $f->{results}[0] }{qw(key revision)} }
    if (defined $key) { row('read the put pair', "$key\@$rev", read_pair('memory', $key, $rev)); }
    # 3. correct it, then read the old pair (changed, followed)
    if (defined $key && (may('write', 'memory') || $FORCE)) {
        my $a = write_memory('correction-1', 'correct', { key => $key, revision => 0 + $rev, content => { category => 'DECISION',
                              summary => 'The harbor crane is painted green, decided on Tuesday.', rationale => 'Blue ran out; green matches the gantry.' } });
        row('correct decision-1', "$key\@$rev", $a);
        row('read the old pair, follow changed', "$key\@$rev", read_pair('memory', $key, $rev));
        push @{ $ST{pairs} }, { source => 'memory', key => $key, revision => $rev, query => 'harbor crane', note => 'the pair before the correction' };
        push @{ $ST{pairs} }, { source => 'memory', key => $a->{key}, revision => $a->{revision}, query => 'harbor crane', note => 'the corrected pair' } if defined $a->{key};
        state_save();
    }
    # 4. records the host owns, ranked beside memory
    my @cand = ({ source => 'host_records', key => 'ticket/41', revision => 3, fields => ['harbor crane inspection', 'due Friday'] },
                { source => 'host_records', key => 'ticket/42', revision => 1, fields => ['canteen menu'] });
    row('find memory+host_records "harbor crane"', '2 candidates', find(query => 'harbor crane', sources => ['memory', 'host_records'], limit => 8, candidates => \@cand));
    # 5. a reference handed in, found, and kept for the restart
    if (may('write', 'host_references') || $FORCE) {
        row('refer docs/plan-7', 'revision=4 fields=[harbor plan, team north]', refer('docs/plan-7', 4, ['harbor plan', 'team north']));
        row('refer docs/old-9', 'revision=1 fields=[harbor ledger]', refer('docs/old-9', 1, ['harbor ledger']));
    } else { row('refer docs/plan-7', 'not sent', 'the client rule on write: version, capability or Bind does not allow it') }
    row('find memory+host_references "harbor"', 'no candidates', find(query => 'harbor', sources => ['memory', 'host_references'], limit => 8));
    # 6. what the user said, handed in; the work run on the host's own model
    if (may('capture', 'memory') || $FORCE) {
        row('offer said-1', '2 parts (user, assistant)', offer('said-1', [
            { id => 'm-1', by => 'user', text => 'From now on we deploy the harbor service on Fridays only.' },
            { id => 'm-2', by => 'assistant', text => 'Understood. I will deploy the harbor service on Fridays only.' } ]));
        step_work('day');
        my $g = find(query => 'Fridays', sources => ['memory'], limit => 8);
        row('find memory "Fridays"', 'limit=8', $g);
        for my $r (@{ $g->{results} || [] }) {
            row('read the captured pair', "$r->{key}\@$r->{revision}", read_pair('memory', $r->{key}, $r->{revision}));
            push @{ $ST{pairs} }, { source => 'memory', key => $r->{key}, revision => $r->{revision}, query => 'Fridays', note => 'captured' };
        }
        state_save();
    } else { row('offer said-1', 'not sent', 'the client rule on capture: ' . ($G{unsupported}{capture} // 'version, capability or Bind does not allow it')) }
    row('gateway stop', 'close of its input', 'status ' . gateway_stop());
}

# Behind a restart of the daemon, the gateway and this host: bind anew and go on from the state file alone.
sub resume {
    step_bind() or return;
    row('state', 'loaded', { root => $ST{root}, writes => [sort keys %{ $ST{writes} }], pairs => scalar @{ $ST{pairs} }, refs => [sort keys %{ $ST{refs} }], order => $ST{order} });
    if (($ST{root} // '') ne ($ENV{DATA_ROOT} // '')) { row('state', 'root differs', "saved under $ST{root}, launched under $ENV{DATA_ROOT}: no write is sent again"); }
    # a task that starts again: each saved pair is read before it is used
    for my $p (@{ $ST{pairs} }) { row("read saved pair ($p->{note})", "$p->{key}\@$p->{revision}", read_pair($p->{source}, $p->{key}, $p->{revision})); }
    row('find memory "harbor crane" (saved query)', 'limit=8', find(query => 'harbor crane', sources => ['memory'], limit => 8));
    # a write whose answer this host treats as lost: sent again under its write_id
    if ((may('write', 'memory') || $FORCE) && ($ST{root} // '') eq ($ENV{DATA_ROOT} // '')) {
        for my $name (sort keys %{ $ST{writes} }) { my $w = $ST{writes}{$name}; row("write sent again: $name", "write_id kept, first answer $w->{settled}", write_memory($name, $w->{form}, $w->{members})); }
    }
    # the same parts handed in again, then work asked
    if (may('capture', 'memory') || $FORCE) {
        for my $name (sort keys %{ $ST{offers} }) { row("offer sent again: $name", 'equal id, by and text', offer($name, $ST{offers}{$name}{parts})); }
        step_work('resume');
    }
    # references stand without a new hand-in; one record is gone at the host, so its reference is retired
    row('find host_references "harbor" (no hand-in since the restart)', 'limit=8', find(query => 'harbor', sources => ['host_references'], limit => 8));
    if (may('write', 'host_references') || $FORCE) {
        row('retire docs/old-9', "order=$ST{refs}{'docs/old-9'}{order}", retire_ref('docs/old-9')) if $ST{refs}{'docs/old-9'};
        row('find host_references "harbor" behind the retire', 'limit=8', find(query => 'harbor', sources => ['host_references'], limit => 8));
    }
    row('gateway stop', 'close of its input', 'status ' . gateway_stop());
}

# A storm: the daemon restarted under a live gateway, then a gateway killed behind a write whose answer is lost.
sub regate { my ($why) = @_; gateway_stop(); row('gateway', $why, "ended with status " . ($G{status} // '?') . "; its log's last line: " . ($G{log}[-1] // 'none')); gateway_start(); step_bind(); }
sub storm {
    step_bind() or return;
    row('put storm-1', '', write_memory('storm-1', 'put', { content => { category => 'NOTE', summary => 'The storm gate closes at wind force nine.', rationale => '' } }));
    system($ENV{RESTART_CMD}) == 0 or die "restart command failed";
    row('daemon', 'stopped and started by the operator while the gateway runs', 'done');
    my $f = find(query => 'storm gate', sources => ['memory'], limit => 4); row('find on the old gateway', '', $f);
    $f = find(query => 'storm gate', sources => ['memory'], limit => 4); row('find on the old gateway, again', '', $f);
    regate('the host ends the old gateway');
    for my $n (1 .. 5) { $f = find(query => 'storm gate', sources => ['memory'], limit => 4); row("find on the new gateway $n", '', $f); last if ($f->{sources}[0]{outcome} // '') ne 'unavailable'; sleep 0.5; }
    $ENV{KILL_AFTER_SEND_ONCE} = 1;
    row('put storm-2, the gateway killed behind the line', '', write_memory('storm-2', 'put', { content => { category => 'NOTE', summary => 'The storm siren is tested on the first Monday.', rationale => '' } }));
    regate('the gateway was killed');
    row('put storm-2 sent again under its write_id', '', write_memory('storm-2', 'put', $ST{writes}{'storm-2'}{members}));
    row('find "storm siren"', 'expect one record', find(query => 'storm siren', sources => ['memory'], limit => 8));
    row('gateway stop', 'close of its input', 'status ' . gateway_stop());
}

# A look: each query of QUERIES (split at '|') is found in SOURCES and each result of memory is read.
sub look {
    step_bind() or return;
    my @src = split /,/, ($ENV{SOURCES} // 'memory');
    for my $q (split /\|/, ($ENV{QUERIES} // '')) {
        my $f = find(query => $q, sources => [@src], limit => 8); row("find \"$q\"", "sources=@src", $f);
        for my $r (grep { $_->{source} eq 'memory' } @{ $f->{results} || [] }) { row('read', "$r->{key}\@$r->{revision}", read_pair('memory', $r->{key}, $r->{revision})); if ($ENV{SAVE}) { push @{ $ST{pairs} }, { source => 'memory', key => $r->{key}, revision => $r->{revision}, query => $q, note => 'saved by a look' }; state_save(); } }
    }
    row('gateway stop', 'close of its input', 'status ' . gateway_stop());
}

# ---------------------------------------------------------------- main
my ($phase, $state, $transcript, @cmd) = @ARGV;
die "usage: ahost.pl day|resume STATE TRANSCRIPT GATEWAY-COMMAND...\n" unless @cmd;
($STATE_FILE, @GATEWAY_CMD) = ($state, @cmd);
open $TR, '>>', $transcript or die "transcript: $!"; $TR->autoflush(1);
state_load(); $ST{root} //= $ENV{DATA_ROOT}; state_save();
gateway_start();
if ($phase eq 'day') { day() } elsif ($phase eq 'resume') { resume() } elsif ($phase eq 'storm') { storm() } else { look() }

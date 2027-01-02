#!/usr/bin/perl
# filter.pl: the host's client as a program in a gateway's place, for the suite's ThroughProgram (seat h685).
# It starts the gateway command that follows its own arguments, hands each request line on, and writes for each the
# answer that its client delivers, with the members that the contract defines and no other.
# STRICT=0 reads JSON with the stock library (JSON::PP), as ahost.pl does; STRICT=1 reads it by the contract's own rules.
use strict; use warnings; use JSON::PP; use IPC::Open3; use IO::Select; use IO::Handle; use Symbol 'gensym'; use Time::HiRes qw(time);
my $J = JSON::PP->new->utf8->canonical; my $STRICT = $ENV{STRICT} // 0;
my ($gin, $gout, $gerr) = (undef, undef, gensym);
my $pid = open3($gin, $gout, $gerr, @ARGV); binmode $_ for $gin, $gout, $gerr, \*STDIN, \*STDOUT; $gin->autoflush(1); STDOUT->autoflush(1);
if (!fork) { close $gin; close $gout; close STDIN; close STDOUT; while (<$gerr>) { } exit 0 }             # the gateway's log is read and dropped
my $buf = ''; my $ended = 0;
sub gateway_line {                                    # one line of the gateway within $wait seconds, or undef
    my ($wait) = @_; my $t = time; my $sel = IO::Select->new($gout);
    while (1) {
        if ((my $i = index($buf, "\n")) >= 0) { my $l = substr($buf, 0, $i); substr($buf, 0, $i + 1) = ''; return $l; }
        return undef if $ended;
        my $left = $t + $wait - time; return undef if $left <= 0;
        next unless $sel->can_read($left);
        my $n = sysread($gout, my $c, 65536); if (!$n) { $ended = 1; if (length $buf) { my $l = $buf; $buf = ''; return $l } return undef }
        $buf .= $c;
    }
}
sub decode_line {
    my ($l) = @_;
    return eval { $J->decode($l) } unless $STRICT;
    return eval { strict_decode($l, $_[1], $_[2]) };
}
# The answer as the contract has a client read it: the members it defines, each unknown word as its fallback.
my %OUTCOME = map { $_ => 1 } qw(complete partial denied unavailable content changed missing reached ended written accepted idle work taken expired);
sub word { my ($w, $known, $fallback) = @_; return (defined $w && !ref $w && $known->{$w}) ? $w : $fallback; }
sub clean {
    my ($op, $a) = @_; my %o = (request_id => $a->{request_id});
    if (defined $a->{refusal}) { $o{refusal} = $a->{refusal}; $o{versions} = $a->{versions} if $op eq 'bind' && ref $a->{versions} eq 'ARRAY'; return \%o; }
    if ($op eq 'bind') {
        @o{qw(version handle)} = @{$a}{qw(version handle)}; $o{scope} = { workspace => $a->{scope}{workspace}, principal => $a->{scope}{principal} };
        my %ops = map { $_ => 1 } qw(find read reach end write capture select summarize edit);
        $o{capabilities} = [map { my $c = $_; my %c = (source => $c->{source}, operations => [grep { !ref && $ops{$_} } @{ $c->{operations} }]);
                                   $c{candidates} = JSON::PP::true if $c->{candidates}; $c{retention} = $c->{retention} if defined $c->{retention} && $c->{retention} =~ /^(durable|reference|transient)$/; \%c }
                            grep { ref eq 'HASH' && defined $_->{source} && !ref $_->{source} && $_->{source} =~ /^[a-z0-9_]{1,64}$/ && ref $_->{operations} eq 'ARRAY' } @{ $a->{capabilities} || [] }];
        $o{unsupported} = [map { { operation => $_->{operation}, reason => $_->{reason} } } grep { ref eq 'HASH' && defined $_->{operation} && defined $_->{reason} } @{ $a->{unsupported} }] if ref $a->{unsupported} eq 'ARRAY' && @{ $a->{unsupported} };
    } elsif ($op eq 'find') {
        $o{results} = [map { my $r = $_; my %r = (source => $r->{source}, key => $r->{key}, revision => $r->{revision});
                              $r{label} = word($r->{label}, { inferred => 1, outdated => 1, disputed => 1 }, 'disputed') if exists $r->{label};
                              if (ref $r->{provenance} eq 'HASH') { my $p = $r->{provenance}; $r{provenance} = { scope => $p->{scope}, map { defined $p->{$_} ? ($_ => $p->{$_}) : () } qw(author applies_to) }; } \%r } @{ $a->{results} }];
        $o{sources} = [map { my $s = $_; my $w = word($s->{outcome}, \%OUTCOME, 'unavailable'); my %s = (source => $s->{source}, outcome => $w);
                              $s{gap} = $s->{gap} if $w eq 'partial'; $s{freshness} = word($s->{freshness}, { current => 1, stale => 1 }, 'stale') if $w eq 'complete' || $w eq 'partial'; \%s } @{ $a->{sources} }];
    } else {
        $o{outcome} = word($a->{outcome}, \%OUTCOME, 'unavailable'); my $w = $o{outcome};
        if ($op eq 'read' && $w eq 'content') {
            $o{revision} = $a->{revision}; $o{content} = { map { $_ => $a->{content}{$_} } qw(category summary rationale) }; my $p = $a->{provenance};
            $o{provenance} = { source_kind => $p->{source_kind}, lineage => $p->{lineage}, scope => $p->{scope}, map { defined $p->{$_} ? ($_ => $p->{$_}) : () } qw(author applies_to) };
            $o{provenance}{label} = word($p->{label}, { inferred => 1, outdated => 1, disputed => 1 }, 'disputed') if exists $p->{label};
        }
        @o{qw(key revision)} = @{$a}{qw(key revision)} if ($op eq 'read' && $w eq 'changed') || ($op eq 'write' && ($w eq 'written' || $w eq 'changed'));
        @o{qw(work_id system prompt max_output_tokens lease_ms)} = @{$a}{qw(work_id system prompt max_output_tokens lease_ms)} if $op eq 'capture' && $w eq 'work';
    }
    return \%o;
}
sub main {
while (my $line = <STDIN>) {
    chomp $line;
    my $req = eval { $J->decode($line) };
    my ($op) = (ref $req eq 'HASH' && keys %$req == 1) ? keys %$req : ();
    my $body = defined $op ? $req->{$op} : undef;
    my $id = (ref $body eq 'HASH' && defined $body->{request_id} && !ref $body->{request_id} && length $body->{request_id}) ? $body->{request_id} : undef;
    if (!defined $id) { print "{\"refusal\":\"malformed_request\"}\n"; next }           # a line that yields no id never leaves this client
    print $gin $line, "\n";
    my $deadline = (ref $body eq 'HASH' && defined $body->{deadline_ms} && $body->{deadline_ms} =~ /^\d+$/) ? $body->{deadline_ms} / 1000 + 0.25 : undef;
    my $wait = $deadline // 60; my $t0 = time; my $answer;
    while (1) {
        my $left = $t0 + $wait - time; last if $left <= 0;
        my $l = gateway_line($left); last unless defined $l;
        my $a = decode_line($l, $op, $body);
        if (!$a && $ENV{FILTER_LOG}) { open my $fl, ">>", $ENV{FILTER_LOG}; print $fl "DISCARDED: $@ LINE: ", substr($l, 0, 700), "\n"; close $fl; }
        next unless ref $a eq 'HASH' && defined $a->{request_id} && !ref $a->{request_id} && $a->{request_id} eq $id;     # not pending: discarded
        next if $STRICT && !fits($op, $body, $a);
        $answer = $a; last;
    }
    if ($answer) { print $J->encode(clean($op, $answer)), "\n"; next }
    if (defined $deadline && $op =~ /^(find|read|write|capture)$/) {                       # the client's own unavailable
        print $J->encode($op eq 'find' ? { request_id => $id, results => [], sources => [map { { source => $_, outcome => 'unavailable' } } @{ $body->{sources} || [] }] }
                                       : { request_id => $id, outcome => 'unavailable' }), "\n"; next;
    }
    last;                                                                                  # no answer to a Bind, a reach or an end: none is written
}
close $gin; waitpid($pid, 0); exit(($? >> 8) == 0 ? 0 : 1);
}

# ---------------------------------------------------------------- the contract's own reading of an answer line (STRICT=1)
# A reader of JSON that keeps what a stock library drops: a name held twice, the written form of a number, and an escape
# of a surrogate outside a pair. A node is [type, value, flags]: o (members as a list of [name, node]), a, s, n, b, z.
use Encode ();
my ($T, $P);
sub ws { $T =~ /\G[ \t\r\n]*/gc }
sub jstring {
    $T =~ /\G"/gc or die "no string\n"; my ($s, $lone) = ('', 0);
    while (1) {
        if ($T =~ /\G([^"\\\x00-\x1f]+)/gc) { $s .= $1 }
        elsif ($T =~ /\G"/gc) { last }
        elsif ($T =~ /\G\\(["\\\/bfnrt])/gc) { my %e = ('"' => '"', '\\' => '\\', '/' => '/', b => "\b", f => "\f", n => "\n", r => "\r", t => "\t"); $s .= $e{$1} }
        elsif ($T =~ /\G\\u([0-9a-fA-F]{4})/gc) {
            my $u = hex $1;
            if ($u >= 0xD800 && $u <= 0xDBFF) { if ($T =~ /\G\\u([dD][c-fC-F][0-9a-fA-F]{2})/gc) { $s .= chr(0x10000 + (($u - 0xD800) << 10) + (hex($1) - 0xDC00)) } else { $lone = 1; $s .= "\x{FFFD}" } }
            elsif ($u >= 0xDC00 && $u <= 0xDFFF) { $lone = 1; $s .= "\x{FFFD}" }
            else { $s .= chr $u }
        } else { die "bad string\n" }
    }
    return ['s', $s, $lone];
}
sub jvalue {
    ws();
    if ($T =~ /\G\{/gc) {
        my @m; my $badname = 0; ws();
        if ($T !~ /\G\}/gc) { while (1) { ws(); my $k = jstring(); $badname ||= $k->[2]; ws(); $T =~ /\G:/gc or die "no colon\n"; push @m, [$k->[1], jvalue()]; ws(); next if $T =~ /\G,/gc; $T =~ /\G\}/gc or die "no end of object\n"; last } }
        return ['o', \@m, $badname];
    }
    if ($T =~ /\G\[/gc) { my @e; ws(); if ($T !~ /\G\]/gc) { while (1) { push @e, jvalue(); ws(); next if $T =~ /\G,/gc; $T =~ /\G\]/gc or die "no end of list\n"; last } } return ['a', \@e]; }
    return jstring() if substr($T, pos($T) // 0, 1) eq '"';
    return ['n', $1, (!defined $2 && !defined $3 && $1 ne '-0') ? 1 : 0] if $T =~ /\G(-?(?:0|[1-9][0-9]*)(\.[0-9]+)?([eE][+-]?[0-9]+)?)/gc;
    return ['b', 1] if $T =~ /\Gtrue/gc; return ['b', 0] if $T =~ /\Gfalse/gc; return ['z'] if $T =~ /\Gnull/gc;
    die "no value\n";
}
# One member of an object the contract defines: at most once, or the line is undecodable.
sub member { my ($o, $name) = @_; my @v = map { $_->[1] } grep { $_->[0] eq $name } @{ $o->[1] }; die "$name held twice\n" if @v > 1; return $v[0]; }
sub once { my ($o, @names) = @_; die "a name that is no text\n" if $o->[2]; member($o, $_) for @names; }
sub text { my ($n, $min, $max, $what) = @_; die "$what is no string\n" unless $n && $n->[0] eq 's'; die "$what holds no text\n" if $n->[2];
           my $b = length Encode::encode('UTF-8', $n->[1]); die "$what out of its bound\n" if $b < $min || $b > $max; return $n->[1]; }
sub whole { my ($n, $max, $what) = @_; die "$what is no integer\n" unless $n && $n->[0] eq 'n' && $n->[2] && $n->[1] !~ /^-/;
            my $d = $n->[1]; die "$what out of its bound\n" if length($d) > length($max) || (length($d) == length($max) && $d gt $max); return 0 + $d; }
sub wordof { my ($n) = @_; return ($n && $n->[0] eq 's' && !$n->[2]) ? $n->[1] : undef; }      # a word that is no string is no word
my $REV = '9007199254740991';
my %DEFINED = (bind => [qw(version handle capabilities unsupported scope)], find => [qw(results sources)], read => [qw(outcome revision key content provenance)],
               reach => ['outcome'], end => ['outcome'], write => [qw(outcome key revision)], capture => [qw(outcome work_id system prompt max_output_tokens lease_ms)]);
sub provenance_of {
    my ($p, $read) = @_; die "provenance is no object\n" unless $p && $p->[0] eq 'o';
    once($p, qw(source_kind lineage label scope author applies_to)); my %o = (scope => wordof(member($p, 'scope')) // die "no scope\n");
    if ($read) { $o{source_kind} = text(member($p, 'source_kind'), 0, 4096, 'source_kind'); $o{lineage} = text(member($p, 'lineage'), 0, 4096, 'lineage'); }
    for my $m (qw(author applies_to)) { my $v = member($p, $m); $o{$m} = text($v, 1, 256, $m) if $v; }
    if (my $l = member($p, 'label')) { $o{label} = wordof($l) // die "label is no string\n" }
    return \%o;
}
sub strict_decode {
    my ($bytes, $op, $body) = @_;
    $T = Encode::decode('UTF-8', $bytes, Encode::FB_CROAK); pos($T) = 0;
    my $top = jvalue(); ws(); die "more behind the value\n" unless pos($T) == length $T; die "no object\n" unless $top->[0] eq 'o';
    once($top, qw(request_id refusal versions), @{ $DEFINED{$op} || [] });
    my %o; my ($id, $refusal) = (member($top, 'request_id'), member($top, 'refusal'));
    die "neither id nor refusal\n" unless $id || $refusal;
    $o{request_id} = text($id, 1, 128, 'request_id') if $id;
    if ($refusal) {
        $o{refusal} = wordof($refusal) // die "refusal is no string\n";
        my $v = member($top, 'versions');
        if ($v && $v->[0] eq 'a' && @{ $v->[1] } >= 1 && @{ $v->[1] } <= 16 && !grep { !($_->[0] eq 'n' && $_->[2] && $_->[1] !~ /^-/ && length($_->[1]) <= 10 && $_->[1] <= 4294967295) } @{ $v->[1] }) { $o{versions} = [map { 0 + $_->[1] } @{ $v->[1] }] }
        return \%o;
    }
    if ($op eq 'bind') {
        $o{version} = whole(member($top, 'version'), '4294967295', 'version'); $o{handle} = text(member($top, 'handle'), 1, 128, 'handle');
        my $s = member($top, 'scope'); die "scope is no object\n" unless $s && $s->[0] eq 'o'; once($s, qw(workspace principal));
        $o{scope} = { workspace => text(member($s, 'workspace'), 1, 256, 'workspace'), principal => text(member($s, 'principal'), 1, 256, 'principal') };
        my $caps = member($top, 'capabilities'); die "capabilities is no list\n" unless $caps && $caps->[0] eq 'a';
        for my $c (@{ $caps->[1] }) {
            next unless $c->[0] eq 'o'; once($c, qw(source operations candidates retention));
            my ($src, $ops, $cand, $ret) = map { member($c, $_) } qw(source operations candidates retention);
            for my $e ($ops && $ops->[0] eq 'a' ? @{ $ops->[1] } : ()) { die "an operation word holds no text\n" if $e->[0] eq 's' && $e->[2] }
            die "a source holds no text\n" if $src && $src->[0] eq 's' && $src->[2];
            next unless $src && $src->[0] eq 's' && $src->[1] =~ /\A[a-z0-9_]{1,64}\z/ && $ops && $ops->[0] eq 'a';
            next if $cand && $cand->[0] ne 'b'; next if $ret && !defined wordof($ret);
            push @{ $o{capabilities} }, { source => $src->[1], operations => [map { $_->[1] } grep { $_->[0] eq 's' } @{ $ops->[1] }], ($cand && $cand->[1] ? (candidates => 1) : ()), ($ret ? (retention => $ret->[1]) : ()) };
        }
        $o{capabilities} //= [];
        if (my $u = member($top, 'unsupported')) { for my $e ($u->[0] eq 'a' ? @{ $u->[1] } : ()) { next unless $e->[0] eq 'o'; once($e, qw(operation reason)); my ($x, $y) = (wordof(member($e, 'operation')), wordof(member($e, 'reason'))); push @{ $o{unsupported} }, { operation => $x, reason => $y } if defined $x && defined $y; } }
    } elsif ($op eq 'find') {
        my ($rs, $ss) = (member($top, 'results'), member($top, 'sources')); die "no results or reports\n" unless $rs && $rs->[0] eq 'a' && $ss && $ss->[0] eq 'a';
        for my $r (@{ $rs->[1] }) {
            die "a result is no object\n" unless $r->[0] eq 'o'; once($r, qw(source key revision label provenance));
            my %r = (source => text(member($r, 'source'), 1, 64, 'source'), key => text(member($r, 'key'), 1, 512, 'key'), revision => whole(member($r, 'revision'), $REV, 'revision'));
            if (my $l = member($r, 'label')) { $r{label} = wordof($l) // die "label is no string\n" }
            if (my $p = member($r, 'provenance')) { $r{provenance} = provenance_of($p, 0) }
            push @{ $o{results} }, \%r;
        }
        for my $s (@{ $ss->[1] }) {
            die "a report is no object\n" unless $s->[0] eq 'o'; once($s, qw(source outcome gap freshness));
            my %s = (source => text(member($s, 'source'), 1, 64, 'source'), outcome => wordof(member($s, 'outcome')) // 'no-word');
            if ($s{outcome} eq 'partial') { $s{gap} = wordof(member($s, 'gap')) // die "no gap\n" }
            if ($s{outcome} eq 'partial' || $s{outcome} eq 'complete') { $s{freshness} = wordof(member($s, 'freshness')) // die "no freshness\n" }
            push @{ $o{sources} }, \%s;
        }
        $o{results} //= []; $o{sources} //= [];
    } else {
        $o{outcome} = wordof(member($top, 'outcome')) // 'no-word'; my $w = $o{outcome};
        for my $m (qw(content provenance)) { my $v = $op eq 'read' ? member($top, $m) : undef; once($v, $m eq 'content' ? qw(category summary rationale) : qw(source_kind lineage label scope author applies_to)) if $v && $v->[0] eq 'o'; }
        if ($op eq 'read' && $w eq 'content') {
            $o{revision} = whole(member($top, 'revision'), $REV, 'revision'); my $c = member($top, 'content'); die "content is no object\n" unless $c && $c->[0] eq 'o';
            $o{content} = { map { $_ => text(member($c, $_), 0, 524288, $_) } qw(category summary rationale) }; $o{provenance} = provenance_of(member($top, 'provenance'), 1);
        }
        if (($op eq 'read' && $w eq 'changed') || ($op eq 'write' && ($w eq 'written' || $w eq 'changed'))) { $o{key} = text(member($top, 'key'), 1, 512, 'key'); $o{revision} = whole(member($top, 'revision'), $REV, 'revision'); }
        if ($op eq 'capture' && $w eq 'work') {
            $o{work_id} = text(member($top, 'work_id'), 1, 128, 'work_id'); $o{system} = text(member($top, 'system'), 0, 65536, 'system'); $o{prompt} = text(member($top, 'prompt'), 0, 262144, 'prompt');
            $o{max_output_tokens} = whole(member($top, 'max_output_tokens'), $REV, 'max_output_tokens'); $o{lease_ms} = whole(member($top, 'lease_ms'), $REV, 'lease_ms');
        }
    }
    return \%o;
}
# An answer is held to its request: what does not fit is discarded, and the pending request runs on.
sub fits {
    my ($op, $b, $a) = @_; return 1 if defined $a->{refusal};
    if ($op eq 'bind') { return scalar grep { $_ == $a->{version} } @{ $b->{versions} || [] } }
    if ($op eq 'find') {
        my @want = @{ $b->{sources} || [] }; my @got = map { $_->{source} } @{ $a->{sources} };
        return 0 unless @{ $a->{results} } <= ($b->{limit} // 0) && "@want" eq "@got";
        my %word = map { $_->{source} => $_->{outcome} } @{ $a->{sources} }; my %seen;
        for my $r (@{ $a->{results} }) { return 0 if !exists $word{ $r->{source} } || $word{ $r->{source} } =~ /^(denied|unavailable)$/ || $seen{"$r->{source}\0$r->{key}"}++ }
        return 1;
    }
    my $w = $a->{outcome};
    if ($op eq 'read') { return 0 if $w eq 'content' && $a->{revision} != $b->{revision}; return 0 if $w eq 'changed' && $a->{key} eq $b->{key} && $a->{revision} == $b->{revision}; return 1 }
    if ($op eq 'write') {
        my ($form) = grep { ref $b->{$_} eq 'HASH' } qw(put correct retire refer); my $f = $b->{ $form // '' } || {}; my $memory = ($b->{source} // '') eq 'memory';
        if ($w eq 'written') { return 0 if $form eq 'correct' && !($a->{key} eq $f->{key} && $a->{revision} != $f->{revision}); return 0 if $form =~ /^(retire|refer)$/ && !($a->{key} eq $f->{key} && $a->{revision} == $f->{revision}); return 1 }
        if ($w eq 'changed') { return 0 if $form eq 'put'; return $memory ? ($form =~ /^(correct|retire)$/ && !($a->{key} eq $f->{key} && $a->{revision} == $f->{revision})) : ($form =~ /^(retire|refer)$/ && $a->{key} eq $f->{key}) }
        return 0 if $w eq 'missing' && $form eq 'put';
    }
    return 1;
}
main();

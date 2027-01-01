#!/usr/bin/perl
# notes-client-faulty.pl: notes-client.pl with one planted fault, named behind "filter:" (the seat's probe of what a pass of the suite can see).
# notes-client.pl: seat h501's own client of the portable contract, written from docs/portable-contract.md.
# It is neither Pi nor OpenCode and names no harness. Two modes:
#
#   notes-client.pl filter <gateway command> [<argument>...]
#       stands between a host (or the conformance suite's ThroughProgram) and a gateway: reads one request
#       line on standard input, sends the client's own line to its gateway, reads one answer line, and writes
#       the answer as the client read it, with the members that the contract defines for a `capture` and the
#       members it was sent for every other operation.
#
#   notes-client.pl chat <workspace> <principal> <host_session> <model program> -- <gateway command> [...]
#       a small chat host: each line on standard input is a message the user typed; the client offers it,
#       asks for work until `idle`, runs each piece on the model program (system on its argument file, prompt
#       on standard input, output on standard output), hands the result back, and prints what it did.
use strict; use warnings;
use JSON::PP; use IPC::Open2; use Time::HiRes qw(time);
my $J = JSON::PP->new->utf8;
my $mode = shift @ARGV // '';
my $FAULT = '';
if ($mode =~ /^filter:(.+)$/) { $FAULT = $1; $mode = 'filter' }
$| = 1;

sub start_gateway { my @cmd = @_; my ($out, $in); my $pid = open2($out, $in, @cmd); $in->autoflush(1); return ($pid, $in, $out) }
sub ask { my ($in, $out, $request) = @_; print $in $J->encode($request), "\n"; my $line = <$out>; return undef unless defined $line; return eval { $J->decode($line) } }

# What the contract's section "Capture" gives an answer of a `capture`.
my %CAPTURE_MEMBERS = map { $_ => 1 } qw(request_id outcome refusal work_id system prompt max_output_tokens lease_ms);
my %CAPTURE_OUTCOMES = map { $_ => 1 } qw(accepted idle work taken expired denied unavailable);

if ($mode eq 'filter') {
    my ($pid, $in, $out) = start_gateway(@ARGV);
    my $status = 0;
    while (my $line = <STDIN>) {
        my $request = eval { $J->decode($line) };
        if (ref $request ne 'HASH' || keys(%$request) != 1) {
            # Not a request of the contract: the gateway refuses it, and the client hands its refusal on.
            print $in $line; my $answer = <$out>; last unless defined $answer; print $answer; next;
        }
        my ($operation) = keys %$request;
        my $body = $request->{$operation};
        if ($FAULT eq "by-user" && $operation eq "capture" && $body->{offer}) { $_->{by} = "user" for @{ $body->{offer}{parts} } }
        if ($FAULT eq "infer-added" && $operation eq "bind") { push @{ $body->{operations} }, "infer" unless grep { $_ eq "infer" } @{ $body->{operations} } }
        if ($FAULT eq "write-id-new" && $operation eq "write") { $body->{write_id} = sprintf("n-%d-%d", $$, ++$main::N) }
        if ($FAULT eq "rationale-dropped" && $operation eq "write") { for my $form (qw(put correct)) { $body->{$form}{content}{rationale} = "" if $body->{$form} } }
        if ($FAULT eq "summary-cut" && $operation eq "write") { for my $form (qw(put correct)) { $body->{$form}{content}{summary} = substr($body->{$form}{content}{summary}, 0, 12) if $body->{$form} } }
        if ($FAULT eq "write-twice" && $operation eq "write") { ask($in, $out, $request) }
        if ($FAULT eq "offer-twice" && $operation eq "capture" && $body->{offer}) { ask($in, $out, $request) }
        my $answer;
        if ($FAULT eq "result-dropped" && $operation eq "capture" && $body->{result}) { $answer = { request_id => $body->{request_id}, outcome => "taken" } }
        else { $answer = ask($in, $out, $request) }
        if (!defined $answer) { $status = 1; last }    # no answer: write none and end
        if ($operation eq 'capture') {
            my %kept = map { $_ => $answer->{$_} } grep { $CAPTURE_MEMBERS{$_} } keys %$answer;
            # A word the client does not know is read as not served.
            $kept{outcome} = 'unavailable' if defined $kept{outcome} && !$CAPTURE_OUTCOMES{ $kept{outcome} };
            delete $kept{lease_ms} if $FAULT eq "lease";
            $kept{outcome} = "taken" if $FAULT eq "expired-as-taken" && ($kept{outcome} // "") eq "expired";
            $kept{outcome} = "accepted" if $FAULT eq "denied-as-accepted" && ($kept{outcome} // "") eq "denied" && $body->{offer};
            $kept{system} = substr($kept{system}, 0, 200) if $FAULT eq "system-cut" && defined $kept{system};
            $kept{system} = "You are a helpful assistant." if $FAULT eq "system-replaced" && defined $kept{system};
            $kept{prompt} = "{}" if $FAULT eq "prompt-replaced" && defined $kept{prompt};
            $kept{lease_ms} = 1 if $FAULT eq "lease-1ms" && defined $kept{lease_ms};
            $kept{max_output_tokens} = 16 if $FAULT eq "tokens-16" && defined $kept{max_output_tokens};
            $answer = \%kept;
        }
        if ($operation eq "write") {
            $answer->{refusal} = "write_id_reused" if $FAULT eq "protected-as-reused" && ($answer->{refusal} // "") eq "record_protected";
            $answer->{outcome} = "missing" if $FAULT eq "changed-as-missing" && ($answer->{outcome} // "") eq "changed";
            if ($FAULT eq "changed-as-missing" && ($answer->{outcome} // "") eq "missing") { delete $answer->{key}; delete $answer->{revision} }
            $answer->{revision} += 0 if defined $answer->{revision};
            $answer->{revision} = 1 if $FAULT eq "revision-1" && defined $answer->{revision} && ($answer->{outcome} // "") eq "written";
        }
        delete $answer->{unsupported} if $FAULT eq "unsupported-dropped" && $operation eq "bind";
        print $J->encode($answer), "\n";
    }
    close $in; waitpid($pid, 0);
    exit($status || ($? >> 8 ? 1 : 0));
}

if ($mode eq 'chat') {
    my ($workspace, $principal, $session, $model, $dash, @cmd) = @ARGV;
    die "usage: notes-client.pl chat <workspace> <principal> <host_session> <model program> -- <gateway command>\n"
        unless defined $dash && $dash eq '--' && @cmd;
    my ($pid, $in, $out) = start_gateway(@cmd);
    my $n = 0;
    my $bind = ask($in, $out, { bind => { request_id => 'bind-1', versions => [2], workspace => $workspace, principal => $principal,
        host_session => $session, sources => ['memory'], operations => [qw(find read capture infer)] } });
    die "no Bind answer\n" unless $bind && $bind->{handle};
    my $handle = $bind->{handle};
    my @unsupported = map { "$_->{operation}:$_->{reason}" } @{ $bind->{unsupported} // [] };
    print "bound version $bind->{version}; memory serves [@{ $bind->{capabilities}[0]{operations} }]; unsupported [@unsupported]\n";
    while (my $typed = <STDIN>) {
        chomp $typed; next if $typed eq '';
        $n++;
        my $offer = ask($in, $out, { capture => { request_id => "offer-$n", handle => $handle, deadline_ms => 5000,
            offer => { parts => [ { id => "$session-msg-$n", by => 'user', text => $typed } ] } } });
        print "message $n offered: ", ($offer->{outcome} // $offer->{refusal} // 'no answer'), "\n";
        my $pieces = 0;
        while (1) {
            my $work = ask($in, $out, { capture => { request_id => "work-$n-$pieces", handle => $handle, deadline_ms => 5000, work => {} } });
            my $word = $work->{outcome} // $work->{refusal} // 'no answer';
            if ($word ne 'work') { print "  work: $word\n"; last }
            $pieces++;
            my $sys = "/tmp/notes-client-system-$$.txt";
            open(my $S, '>', $sys) or die; print $S $work->{system}; close $S;
            my ($mo, $mi); my $mpid = open2($mo, $mi, $model, $sys); print $mi $work->{prompt}; close $mi;
            my $output = do { local $/; <$mo> }; waitpid($mpid, 0); unlink $sys;
            utf8::decode($output);
            my $result = ask($in, $out, { capture => { request_id => "result-$n-$pieces", handle => $handle, deadline_ms => 5000,
                result => { work_id => $work->{work_id}, output => $output } } });
            print "  piece $pieces (lease $work->{lease_ms} ms, ", length($work->{prompt}), " prompt characters): result ",
                ($result->{outcome} // $result->{refusal} // 'no answer'), "\n";
            last if $pieces >= 12;    # the client's own bound on one message's pieces
        }
    }
    close $in; waitpid($pid, 0);
    exit 0;
}
die "usage: notes-client.pl filter|chat ...\n";

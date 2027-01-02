#!/usr/bin/perl
# giveup.pl: a host whose model bridge has one bug (it names the host's own part ids in its output) hands in one
# statement of its user and runs the work each time it is handed out. Counts the leases until the build stops handing
# the part out, then hands the same part in again, then under a new id with the bug repaired.
# usage: giveup.pl GATEWAY-COMMAND...   (prints one line an event, with seconds since its start)
use strict; use warnings; use JSON::PP; use IPC::Open3; use Symbol 'gensym'; use Time::HiRes qw(time sleep);
my @cmd = @ARGV; my $J = JSON::PP->new->utf8->canonical; my $t0 = time; my $n = 0; $| = 1;
my ($in, $out, $err) = (undef, undef, gensym);
my $pid = open3($in, $out, $err, @cmd); $in->autoflush(1);
if (!fork) { while (<$err>) { } exit 0 }                        # the log is read and dropped
sub ask { my ($op, $body) = @_; $body->{request_id} = 'g-' . ++$n; print $in $J->encode({ $op => $body }), "\n"; my $l = <$out>; return $J->decode($l); }
sub say_ { printf "%7.1f s  %s\n", time - $t0, join(' ', @_); }
my $text = 'The ferry desk never refunds a ticket after departure.';
my $b = ask('bind', { versions => [2], workspace => 'giveup-ws', principal => 'ada', host_session => 'g-1', sources => ['memory'], operations => [qw(find read capture infer)] });
my $h = $b->{handle}; say_('bind', $b->{version});
sub cap { my ($form, $m) = @_; return ask('capture', { handle => $h, deadline_ms => 5000, $form => $m }); }
sub doc { my ($mid) = @_; return $J->encode({ version => 1, decisions => [{ message_id => $mid, memories => [{ category => 'PROJECT_RULES', content => $text, quote => $text, speaker => 'user', lifetime => 'lasting' }] }] }); }
say_('offer t-1:', cap('offer', { parts => [{ id => 't-1', by => 'user', text => $text }] })->{outcome});
my ($leases, $idle_since, $last_lease) = (0, undef, time);
while (1) {
    my $w = cap('work', {});
    if (($w->{outcome} // '') eq 'work') {
        $leases++; $idle_since = undef;
        my $r = cap('result', { work_id => $w->{work_id}, output => doc('t-1') });     # the bug: the host's own part id
        say_("lease $leases", sprintf('(%.0f s behind the one before)', time - $last_lease), 'result:', $r->{outcome}); $last_lease = time;
    } else {
        $idle_since //= time;
        last if time - $idle_since > 420 || time - $t0 > 1500;
        sleep 1;
    }
}
say_("no work for 420 s: $leases leases in all, each result answered as above");
say_('find "ferry desk":', $J->encode(ask('find', { handle => $h, query => 'ferry desk', sources => ['memory'], limit => 4, deadline_ms => 2000 })->{results}));
say_('the same part handed in again (t-1, equal text):', cap('offer', { parts => [{ id => 't-1', by => 'user', text => $text }] })->{outcome});
sleep 3; my $w = cap('work', {}); say_('work:', $w->{outcome});
say_('the same text under a new id (t-1-again):', cap('offer', { parts => [{ id => 't-1-again', by => 'user', text => $text }] })->{outcome});
for my $try (1 .. 20) { $w = cap('work', {}); last if ($w->{outcome} // '') eq 'work'; sleep 1; }
say_('work:', $w->{outcome});
if (($w->{outcome} // '') eq 'work') { my $mid = $J->decode($w->{prompt})->{messages}[0]{id}; say_("result with the bug repaired (message_id $mid):", cap('result', { work_id => $w->{work_id}, output => doc($mid) })->{outcome}); }
sleep 1;
say_('find "ferry desk":', $J->encode(ask('find', { handle => $h, query => 'ferry desk', sources => ['memory'], limit => 4, deadline_ms => 2000 })->{results}));
close $in; waitpid($pid, 0);

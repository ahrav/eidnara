#!/usr/bin/perl
# gw.pl: the step driver of seat h501's own client. It stands at a gateway's pipes in a host's place:
# starts the gateway, sends each line of a step file, reads one answer line for each, and logs both.
#
#   gw.pl <log> <steps file> -- <gateway command> [<argument>...]
#
# A step is one JSON line. Lines that begin with "#" are copied to the log. A line {"_sleep":ms} waits.
# Before a line is sent, "@handle@", "@work_id@", "@key@" are replaced by the values that the last answer
# that held them gave, "@revision@" (with its quotes) by the number, and "@file:PATH@" (with its quotes) by
# the JSON string of that file's bytes.
use strict; use warnings;
use JSON::PP; use IPC::Open3; use IO::Select; use Time::HiRes qw(time sleep); use Symbol 'gensym';
my ($log, $steps, $dash, @cmd) = @ARGV;
die "usage: gw.pl <log> <steps> -- <gateway command>\n" unless defined $dash && $dash eq '--' && @cmd;
open(my $L, '>>', $log) or die "log: $!"; $L->autoflush(1);
my $errfile = "$log.stderr";
open(my $E, '>>', $errfile) or die "stderr file: $!";
my ($in, $out);
my $pid = open3($in, $out, '>&' . fileno($E), @cmd);
$in->autoflush(1);
my $json = JSON::PP->new->utf8->canonical(0);
my %held;
my $t0 = time;
sub stamp { sprintf('%8.3f', time - $t0) }
open(my $F, '<', $steps) or die "steps: $!";
my $sel = IO::Select->new($out);
my $buf = '';
sub read_line {
    my ($wait) = @_;
    my $end = time + $wait;
    while ($buf !~ /\n/) {
        my $left = $end - time; return undef if $left <= 0;
        if ($sel->can_read($left)) {
            my $n = sysread($out, $buf, 1 << 20, length $buf);
            return undef unless $n;    # end of output
        }
    }
    $buf =~ s/^([^\n]*)\n//; return $1;
}
while (my $line = <$F>) {
    chomp $line; next if $line eq '';
    if ($line =~ /^#/) { print $L "$line\n"; next }
    if ($line =~ /^\{"_sleep":(\d+)\}$/) { sleep($1 / 1000); print $L stamp(), " .. slept $1 ms\n"; next }
    $line =~ s/\@handle\@/$held{handle}/g if defined $held{handle};
    $line =~ s/\@work_id\@/$held{work_id}/g if defined $held{work_id};
    $line =~ s/\@key\@/$held{key}/g if defined $held{key};
    $line =~ s/"\@revision\@"/$held{revision}/g if defined $held{revision};
    $line =~ s{"\@file:([^@]+)\@"}{ local $/; open(my $X, '<', $1) or die "file $1: $!"; my $b = <$X>; JSON::PP->new->allow_nonref->ascii->encode(decode_utf8_loose($b)) }ge;
    print $L stamp(), " >> $line\n";
    print $in "$line\n";
    my $ans = read_line(70);
    if (!defined $ans) { print $L stamp(), " << (no answer line: the gateway's output ended or 70 s passed)\n"; last }
    print $L stamp(), " << $ans\n";
    my $a = eval { $json->decode($ans) };
    if (ref $a eq 'HASH') {
        for my $k (qw(handle work_id key revision)) { $held{$k} = $a->{$k} if defined $a->{$k} && !ref $a->{$k} }
        if (ref $a->{results} eq 'ARRAY' && @{ $a->{results} }) {
            $held{key} = $a->{results}[0]{key}; $held{revision} = $a->{results}[0]{revision};
        }
    }
}
close $in;
waitpid($pid, 0);
print $L stamp(), " .. gateway exit status ", ($? >> 8), "\n";
sub decode_utf8_loose { my ($b) = @_; utf8::decode($b); return $b }

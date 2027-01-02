#!/usr/bin/perl
# raw.pl: send the lines of a file to one gateway, one at a time, and print each answer with the gateway's log line.
# In a line, @H@ stands for the handle that the first bound answer named. Lines that start with # are printed as titles.
# usage: raw.pl LINES-FILE GATEWAY-COMMAND...
use strict; use warnings; use JSON::PP; use IPC::Open3; use IO::Select; use Symbol 'gensym'; use Time::HiRes qw(time);
my ($file, @cmd) = @ARGV; die "usage\n" unless @cmd;
my ($in, $out, $err) = (undef, undef, gensym);
my $pid = open3($in, $out, $err, @cmd); $in->autoflush(1);
my $J = JSON::PP->new->utf8->canonical; my $handle = 'none'; my $work = 'nowork'; my %buf = (o => '', e => '');
sub drain {                                         # read both streams for up to $wait seconds, or until an answer line came
    my ($wait, $want_answer) = @_; my @got; my $t = time; my $answered = 0;
    my $sel = IO::Select->new($out, $err);
    while (time - $t < $wait) {
        my @r = $sel->can_read(0.05);
        for my $h (@r) {
            my $k = $h == $out ? 'o' : 'e';
            my $n = sysread($h, my $c, 65536); if (!$n) { $sel->remove($h); next }
            $buf{$k} .= $c;
            while ($buf{$k} =~ s/^([^\n]*)\n//) { push @got, [$k, $1]; $answered = 1 if $k eq 'o'; }
        }
        last if !$sel->count;
        last if $want_answer && $answered && !@r;   # the answer came and the streams are quiet
    }
    return @got;
}
open my $f, '<', $file or die "$file: $!";
while (my $line = <$f>) {
    chomp $line; next unless length $line;
    if ($line =~ /^#/) { print "$line\n"; next }
    if ($line =~ /^!sleep (\S+)/) { select(undef, undef, undef, $1); print "  -- slept $1 s\n"; next }
    $line =~ s/\@W\@/$work/g;
    $line =~ s/\@H\@/$handle/g;
    my $show = $line; $show =~ s/\Q$handle\E/\@H\@/g if $handle ne 'none';
    print "  >> ", (length($show) > 600 ? substr($show, 0, 600) . '…' : $show), "\n";
    print $in $line, "\n";
    for my $g (drain(8, 1)) {
        my ($k, $t) = @$g;
        if ($k eq 'o') { my $a = eval { $J->decode($t) }; $handle = $a->{handle} if $a && $a->{handle} && $handle eq 'none'; $work = $a->{work_id} if $a && $a->{work_id}; }
        $t =~ s/\Q$handle\E/\@H\@/g if $handle ne 'none';
        print "  ", ($k eq 'o' ? '<<' : 'LG'), " ", (length($t) > ($ENV{RAW_MAX} // 900) ? substr($t, 0, ($ENV{RAW_MAX} // 900)) . '…' : $t), "\n";
    }
}
close $in;
for my $g (drain(3, 0)) { print "  ", ($g->[0] eq 'o' ? '<<' : 'LG'), " $g->[1]\n"; }
waitpid($pid, 0); print "  -- gateway exit status ", $? >> 8, "\n";

#!/usr/bin/perl
# dxgen.pl: writes the session files of a differential run: the same lines for two builds over two equal stores.
# Each session is one gateway: a Bind and then requests. usage: dxgen.pl OUT-DIR
use strict; use warnings; use JSON::PP;
my $dir = shift or die "usage\n"; my $J = JSON::PP->new->utf8->canonical; my $n = 0;
my %id = (n1 => 'mem_de658c54e83a49d2d483b6f65f64a63b', n2 => 'mem_e572575601654b8b0a3e88745508d835', n3 => 'mem_ce5147fe28efde0eb43c7a4d354eb1c3',
          n5 => 'mem_e254572435a9c57382f76b5ce5b36a54', n9 => 'mem_709abf9b28af4a944326578ce013dbe8', n9c => 'mem_7781a70955f4680fe6f1b7b396e14b88',
          n10 => 'mem_c5115edfebfbc5addc8c9c0482c0a501', n11 => 'mem_dd750c177963b726b7ea8f7b6653d5e4', n12 => 'mem_7e43c6f01895f744490f0a78ab732e5a',
          n13 => 'mem_f997f9e7bd0217e26b40b28f1d2afed1', m1 => 'mem_e8b5c8f57a3a0cd43fd2cb41c0a99d57', none => 'mem_00000000000000000000000000000000');
sub line { my ($op, $b) = @_; $b->{request_id} = 'x' . ++$n; return $J->encode({ $op => $b }); }
sub bind_ { my (%b) = @_; return line('bind', { workspace => 'dx-a', principal => 'ada', host_session => 'dx', %b }); }
sub session { my ($name, @lines) = @_; open my $f, '>', "$dir/$name.lines" or die; print $f "$_\n" for @lines; close $f; }
my @queries = ('harbor', 'harbor crane', 'HARBOR', 'crane harbor blue', '', 'zzz', "caf\x{e9}", "\x{fc}n\x{ef}c\x{f6}d\x{e9}", 'harbor-opens', 'six.', 'toll five', 'toll four',
               'ferry', 'ada', 'own note', 'night glare', 'a', 'the', 'Harbor Master', 'lamp dawn quay', 'gantry', 'capitals tower');
my @cand = ({ source => 'host_records', key => 'ticket/41', revision => 3, fields => ['harbor crane inspection', 'due Friday'] },
            { source => 'host_records', key => 'ticket/42', revision => 1, fields => ['canteen menu'] },
            { source => 'host_records', key => 'ticket/43', revision => 0, fields => ['HARBOR toll', 'five'] });
sub finds {
    my ($alias) = @_; my @l;
    for my $q (@queries) {
        for my $limit (1, 3, 32) {
            push @l, line('find', { handle => '@H@', query => $q, sources => ['memory'], limit => $limit, deadline_ms => 3000 });
            push @l, line('find', { handle => '@H@', query => $q, sources => ['memory', 'host_records'], limit => $limit, deadline_ms => 3000, candidates => \@cand });
            push @l, line('find', { handle => '@H@', query => $q, sources => ['host_records', 'memory'], limit => $limit, deadline_ms => 3000, candidates => [] });
            push @l, line('find', { handle => '@H@', query => $q, sources => ['host_records'], limit => $limit, deadline_ms => 3000, candidates => [@cand[0, 2]] });
            push @l, line('find', { handle => '@H@', query => $q, sources => [$alias, 'memory'], limit => $limit, deadline_ms => 3000 }) if $alias;
        }
    }
    return @l;
}
sub reads {
    my ($alias) = @_; my @l;
    for my $k (sort keys %id) { for my $rev (1, 2, 7) {
        push @l, line('read', { handle => '@H@', source => 'memory', key => $id{$k}, revision => $rev, deadline_ms => 3000 });
        push @l, line('read', { handle => '@H@', source => $alias, key => $id{$k}, revision => $rev, deadline_ms => 3000 }) if $alias && $rev == 1;
    } }
    push @l, line('read', { handle => '@H@', source => 'host_records', key => 'ticket/41', revision => 3, deadline_ms => 3000 });
    push @l, line('read', { handle => '@H@', source => 'nowhere', key => $id{n1}, revision => 1, deadline_ms => 3000 });
    return @l;
}
my @src1 = (sources => ['memory', 'host_records'], operations => ['find', 'read']);
session('v1-finds', bind_(versions => [1], @src1), finds());
session('v1-reads', bind_(versions => [1], @src1), reads());
session('v2-finds', bind_(versions => [1, 2], @src1), finds());
session('v2-reads', bind_(versions => [2], @src1), reads());
session('v2-bob', bind_(versions => [2], principal => 'bob', @src1), reads(), (finds())[0 .. 39]);
session('v1-carol', bind_(versions => [1], principal => 'carol', @src1), reads(), (finds())[0 .. 39]);
my @src2 = (versions => [2], sources => ['memory', 'host_records', 'team', 'shop'], operations => ['find', 'read', 'reach', 'end']);
session('v2-reach', bind_(@src2),
    line('find', { handle => '@H@', query => 'harbor', sources => ['team'], limit => 5, deadline_ms => 3000 }),
    line('reach', { handle => '@H@', sources => [{ source => 'team', workspace => 'dx-b' }] }),
    finds('team'), reads('team'),
    line('reach', { handle => '@H@', sources => [{ source => 'shop', workspace => 'dx-c' }] }),
    line('find', { handle => '@H@', query => 'harbor', sources => ['shop', 'team'], limit => 5, deadline_ms => 3000 }),
    line('end', { handle => '@H@', source => 'team' }),
    line('find', { handle => '@H@', query => 'harbor', sources => ['team', 'memory'], limit => 5, deadline_ms => 3000 }),
    line('read', { handle => '@H@', source => 'team', key => $id{m1}, revision => 1, deadline_ms => 3000 }),
    line('reach', { handle => '@H@', sources => [{ source => 'team', workspace => 'dx-b' }] }),
    line('end', { handle => '@H@', source => 'memory' }),
    line('find', { handle => '@H@', query => 'harbor', sources => ['memory', 'host_records'], limit => 5, deadline_ms => 3000, candidates => \@cand }),
    line('end', { handle => '@H@' }),
    line('find', { handle => '@H@', query => 'harbor', sources => ['memory'], limit => 5, deadline_ms => 3000 }),
    bind_(@src2));
session('v2-reach-same', bind_(@src2),
    line('reach', { handle => '@H@', sources => [{ source => 'team', workspace => 'dx-a' }] }),
    line('reach', { handle => '@H@', sources => [{ source => 'team', workspace => 'dx-b' }, { source => 'shop', workspace => 'dx-b' }] }),
    line('reach', { handle => '@H@', sources => [{ source => 'memory', workspace => 'dx-b' }] }),
    line('reach', { handle => '@H@', sources => [{ source => 'other', workspace => 'dx-b' }] }),
    line('reach', { handle => '@H@', sources => [{ source => 'team', workspace => 'dx-b', directory => '/nonexistent/dir', existing_project => JSON::PP::true }] }),
    line('reach', { handle => '@H@', sources => [{ source => 'team', workspace => 'dx-b' }, { source => 'shop', workspace => 'dx-a2' }] }),
    line('find', { handle => '@H@', query => 'harbor', sources => ['team', 'shop', 'memory'], limit => 9, deadline_ms => 3000 }));
session('v1-reach', bind_(versions => [1], sources => ['memory', 'team'], operations => ['find', 'read', 'reach', 'end']),
    line('reach', { handle => '@H@', sources => [{ source => 'team', workspace => 'dx-b' }] }),
    line('end', { handle => '@H@', source => 'team' }),
    line('find', { handle => '@H@', query => 'harbor', sources => ['team', 'memory'], limit => 5, deadline_ms => 3000 }),
    line('end', { handle => '@H@' }),
    line('find', { handle => '@H@', query => 'harbor', sources => ['memory'], limit => 5, deadline_ms => 3000 }));
# Binds that are refused leave the gateway open, so one session holds many; the last one binds.
my %ok = (versions => [1, 2], workspace => 'dx-a', principal => 'ada', host_session => 'dx', sources => ['memory'], operations => ['find', 'read']);
sub raw { my ($text) = @_; $n++; $text =~ s/\@N\@/x$n/g; return $text; }
my @binds = map { my %b = (%ok, %$_); $b{request_id} = 'x' . ++$n; delete $b{$_} for grep { !defined $b{$_} } keys %b; $J->encode({ bind => \%b }) } (
    { versions => [] }, { versions => [0] }, { versions => [3] }, { versions => [2, 2] }, { versions => [4294967296] }, { versions => ['1'] },
    { workspace => '' }, { principal => '' }, { host_session => undef }, { sources => [] }, { sources => ['Memory'] }, { sources => ['memory', 'memory'] },
    { operations => [] }, { operations => ['find', 'fly'] }, { directory => 'relative/path' }, { existing_project => JSON::PP::true },
    { directory => '/nonexistent/dir/for/dx', existing_project => JSON::PP::true }, { directory => '/nonexistent/dir/for/dx' },
    { existing_project => JSON::PP::false }, { harness => 'perl' }, { workspace => 'w' x 257 }, { sources => [map { "s$_" } 1 .. 17] });
session('binds', @binds, bind_(versions => [1, 2], sources => ['memory', 'x1', 'x2'], operations => ['find', 'read', 'fly', 'write', 'capture', 'infer', 'select']),
    bind_(versions => [1, 2], sources => ['memory'], operations => ['find', 'read']));
session('malformed', bind_(versions => [2], sources => ['memory', 'host_records', 'team'], operations => ['find', 'read', 'reach', 'end']), map { raw($_) }
    'not json at all', '{}', '[]', '{"find":{}}', '{"find":[]}', '{"fly":{"request_id":"@N@"}}', '{"find":{"request_id":"@N@"},"read":{"request_id":"@N@"}}',
    '{"find":{"request_id":"@N@","handle":"@H@","query":"harbor","sources":["memory"],"limit":0,"deadline_ms":3000}}',
    '{"find":{"request_id":"@N@","handle":"@H@","query":"harbor","sources":["memory"],"limit":5,"deadline_ms":0}}',
    '{"find":{"request_id":"@N@","handle":"@H@","query":"harbor","sources":["memory"],"limit":5,"deadline_ms":5001}}',
    '{"find":{"request_id":"@N@","handle":"@H@","query":"harbor","sources":["memory"],"limit":5.0,"deadline_ms":3000}}',
    '{"find":{"request_id":"@N@","handle":"@H@","query":"harbor","sources":[],"limit":5,"deadline_ms":3000}}',
    '{"find":{"request_id":"@N@","handle":"@H@","query":null,"sources":["memory"],"limit":5,"deadline_ms":3000}}',
    '{"find":{"request_id":"@N@","handle":"@H@","query":"harbor","sources":["memory"],"limit":5,"deadline_ms":3000,"project":"p"}}',
    '{"find":{"request_id":"@N@","handle":"@H@","query":"harbor","query":"crane","sources":["memory"],"limit":5,"deadline_ms":3000}}',
    '{"find":{"request_id":"@N@","handle":"wrong","query":"harbor","sources":["memory"],"limit":5,"deadline_ms":3000}}',
    '{"find":{"request_id":"@N@","handle":"@H@","query":"harbor","sources":["memory"],"limit":5,"deadline_ms":3000,"candidates":[{"source":"memory","key":"k","revision":1,"fields":[]}]}}',
    '{"find":{"request_id":"@N@","handle":"@H@","query":"harbor","sources":["host_records"],"limit":5,"deadline_ms":3000,"candidates":[{"source":"host_records","key":"k","revision":1,"fields":["a"]},{"source":"host_records","key":"k","revision":2,"fields":["b"]}]}}',
    '{"find":{"request_id":"@N@","handle":"@H@","query":"harbor","sources":["host_records"],"limit":5,"deadline_ms":3000,"candidates":[{"source":"host_records","key":"k","revision":-1,"fields":["a"]}]}}',
    '{"find":{"request_id":"@N@","handle":"@H@","query":"\ud800","sources":["memory"],"limit":5,"deadline_ms":3000}}',
    '{"read":{"request_id":"@N@","handle":"@H@","source":"memory","key":"","revision":1,"deadline_ms":3000}}',
    '{"read":{"request_id":"@N@","handle":"@H@","source":"memory","key":"k","revision":9007199254740992,"deadline_ms":3000}}',
    '{"read":{"request_id":"@N@","handle":"@H@","source":"memory","key":"k","deadline_ms":3000}}',
    '{"read":{"request_id":"@N@","handle":"@H@","source":"memory","key":"k","revision":1,"deadline_ms":3000,"user":"u"}}',
    '{"read":{"request_id":"","handle":"@H@","source":"memory","key":"k","revision":1,"deadline_ms":3000}}',
    '{"reach":{"request_id":"@N@","handle":"@H@","sources":[]}}', '{"reach":{"request_id":"@N@","handle":"@H@","sources":[{"source":"team"}]}}',
    '{"reach":{"request_id":"@N@","handle":"@H@","sources":[{"source":"host_records","workspace":"dx-b"}]}}',
    '{"reach":{"request_id":"@N@","handle":"@H@","sources":[{"source":"team","workspace":"dx-b"},{"source":"team","workspace":"dx-c"}]}}',
    '{"end":{"request_id":"@N@","handle":"@H@","source":"memory","deadline_ms":3000}}', '{"end":{"request_id":"@N@","handle":"@H@","source":"host_records"}}',
    '{"end":{"request_id":"@N@","handle":"wrong"}}', '{"end":{"request_id":"@N@"}}',
    ' {"read" : {"request_id":"@N@", "handle":"@H@", "source":"memory", "key":"k", "revision":1, "deadline_ms":3000}} ',
    '{"read":{"request_id":"@N@","handle":"@H@","source":"memory","key":"k","revision":1,"deadline_ms":3000}}{"x":1}');
print "$n lines\n";

undef $/;
$_ = <STDIN>;
my $old = "      let response;\n      try {\n        response = await client.call({\n          sessionId: input.sessionId,\n          projectRoot: input.projectRoot,\n          method: \"memory.capture\",";
my $at = index($_, $old);
die "missing" if $at < 0;
die "twice" if index($_, $old, $at + 1) >= 0;
my $new = "      if (process.env.H255_COUNT) (await import(\"node:fs\")).appendFileSync(process.env.H255_COUNT, Date.now() + \" \" + batch.length + \" \" + bytes + \"\\n\");\n" . $old;
substr($_, $at, length($old)) = $new;
print;

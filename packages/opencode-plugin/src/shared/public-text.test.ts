import { describe, expect, test } from "bun:test";
import { plain } from "../testing/plain";
import { sanitizePublicText } from "./public-text";

// In each text here `Zq` begins a piece of a secret.
const PIECE = /Zq/;

describe("sanitizePublicText on a secret behind a name", () => {
    const LINES = plain([
        "password¦: V",
        "password¦ = V",
        "export DB_PASSWORD¦=V",
        '"password¦": V',
        "'pwd¦': V",
        "**Password¦:** V",
        "Server=db;Pwd¦=V;Database=app",
        "Pwd¦=V;Server=db",
        "x --password¦ V --next",
        "x --password¦=V",
        plain("mysql -uroot -p¦¦V app"),
        plain("docker login -u me -p¦¦ V host"),
        plain("sshpass -p¦¦ V ssh host"),
        "docker login \\\n  --password¦ V",
        "docker login \\\r\n  --password¦ V",
        plain("mysql \\\n  -p¦¦V app"),
        "x --password \\\n  V",
        "password¦:\nV",
        "password¦:\r\n\r\n  V",
        "DB_PASSWORD¦=\nV",
        "Authorization¦: V",
        "Authorization¦=V",
        "Authorization¦:\nV",
        "HTTP_AUTHORIZATION¦=V",
        "Authorization¦: Digest a=b, nonce=\n  V",
        "Authorization¦: Digest nonce=\nV",
        "Authorization¦: Bearer\n  V",
        "Cookie¦: V",
        "It says password¦=V when I start",
    ]);
    const VALUES = [
        "Zq1 Zq2",
        "'Zq1 Zq2'Zq3",
        'Zq1"Zq2 Zq3"Zq4',
        "'Zq1'\\''Zq2 Zq3'",
        "Zq1\\ Zq2",
        "Zq1\\\nZq2 Zq3",
        "it'sZq1 Zq2",
        "/Zq1 Zq2",
        "~Zq1",
        "$Zq1 Zq2",
        "$(Zq1 Zq2)",
        "%Zq1",
        "<Zq1> Zq2",
        "{Zq1 Zq2",
        "{{Zq1}} Zq2",
        "[Zq1 Zq2",
        "-Zq1",
        "#Zq1",
        "Zq1;Zq2,Zq3)Zq4",
        "true Zq1",
        "12 Zq1",
        "null,Zq1",
        '"Zq1\\" Zq2"',
        '"Zq1\nZq2 Zq3"',
        '"Zq1\\"\nZq2"',
        "'Zq1\n\nZq2'",
        '"""\nZq1\n\nZq2"""',
    ];

    test.each(LINES)("shows no piece of it in %j", (line) => {
        for (const value of VALUES) {
            const text = `The start\n${line.replace("V", () => value)}\n\nthe end`;
            const shown = sanitizePublicText(text);
            expect(shown, text).not.toMatch(PIECE);
            expect(shown, text).toStartWith("The start\n");
            expect(shown, text).toMatch(/<REDACTED>(?:\n\nthe end)?$/);
        }
    });

    test("shows none behind a second name in the same line", () => {
        const firsts = plain([
            "password¦: a",
            '{"password¦":"a"',
            "password¦: [1]",
            "x --password¦ a",
            plain("mysql -p¦¦a x"),
            "password¦:\na",
        ]);
        const seconds = plain(['"credentials¦": V', "token¦=V", "tokens¦: V", '\\"token¦\\": V']);
        const values = [
            ["[", "]"],
            ['["x", {"k": [', "]}]"],
            ['"""', '"""'],
            ["'''", "'''"],
            ['"', '"'],
            ["'", "'"],
        ] as const;
        for (const first of firsts)
            for (const second of seconds)
                for (const [opens, closes] of values) {
                    const open = second.replace("V", () => opens);
                    for (const gap of ["\n", "\n\n"]) {
                        const lines = ["The start", `${first}, ${open}`, "Zq1,", "Zq2", closes];
                        const text = `${lines.join(gap)}\n\nthe end`;
                        const shown = sanitizePublicText(text);
                        expect(shown, text).not.toMatch(PIECE);
                        expect(shown, text).toStartWith("The start");
                    }
                }
    });

    test("shows nothing that the private masks hide", () => {
        const names = plain([
            "password¦:",
            "DB_PASSWORD¦=",
            '"token¦":',
            "--password",
            "Pwd¦=",
            "passwords¦: [",
        ]);
        const headers = plain([
            "Authorization¦:",
            "Authorization¦: Digest a=",
            "Authorization¦: Bearer",
            "Cookie¦:",
        ]);
        const gaps = [" ", "\n", "\r\n  ", "\n\n", " \\\n ", ",\n", ' "', " a=b,\n "];
        const values = plain([
            "Zq1",
            "Zq1,\nZq2",
            "'Zq1'\nb",
            "a=Zq1",
            "password¦: Zq1",
            "a=b; c=Zq1",
            "Zq1]\nb",
        ]);
        for (const name of [...names, ...headers])
            for (const gap of gaps)
                for (const value of values)
                    expect(sanitizePublicText(`${name}${gap}${value}\nthe end`)).not.toMatch(PIECE);
    });
});

describe("sanitizePublicText on each text that once came through", () => {
    test.each(
        plain([
            // A name with nothing behind it, and a second one.
            "password¦:\n\n  Zq1 Zq2\nend",
            "password¦:\nuser: Zq1\nend",
            "DB_PASSWORD¦=\npassword¦: Zq1 b\nend",
            "Authorization¦:\nCookie¦: a=Zq1; c=Zq2\nend",
            "password¦:\n--token Zq1 b\nend",
            "x --api_key¦ Zq1 b\nend",
            "x --api_key\nZq1 b\nend",
            "password¦: a token¦=\nZq1\nend",
            "password¦: a\ntoken¦:\n\nZq1\nend",
            "TOKEN¦=\r\nDB_PWD¦=Zq1",
            "AUTH_TOKEN¦=\nbob:Zq1",
            "TOKEN¦=\nhttps://host/Zq1",
            'SECRET¦ =\nCookie¦="Zq1 kq7"',
            "x --password \\\n  Zq1 --y",
            // A header goes on.
            "Authorization¦: Digest nonce=\r\nZq1\r\nend",
            'Authorization¦: Digest a="b"\n  , nonce="c",\n  token¦="Zq1"\nend',
            "Authorization¦:\n  Bearer\n  Zq1\nend",
            "Authorization¦: Basic\n\nZq1\nend",
            "Authorization¦: Digest a=b,\n\nc=Zq1\n, e=Zq2",
            "Cookie¦: a=b;\n  c=Zq1\n\n  d=Zq2",
            // A value of many lines.
            "- password¦: |\n    Zq1\n\n    Zq2\n  user: bob",
            'passwords¦: [\n  "Zq1",\n\n  ["Zq2"]\n]\nend',
            'He wrote "password¦: a\n\nZq1" and left\nend',
            'It said "password¦=Zq1" for "b"\nand "Zq2"',
            "passwords¦: ['}]', it's,\n 'b\\']',\n\n'Zq1'\n]\nend",
            'passwords¦: ["a"], ["b",\n\n"Zq1"]\nend',
            '{"password¦":"a\nb","token¦":[\n"c"\n], "secret¦": """\n\nZq1\n"""}\nend',
            '{"password¦":"a"}, "tokens¦": [\n\n"Zq1"]',
            'token¦ = """\nZq1 "quoted\n\nZq2"""\nend',
            // A name of a password has a text behind it, also one that looks like a switch or a count.
            "Server=db;Pwd¦=true Zq1;Database=app",
            "auth¦: null,a Zq1".replace("null,a", "'null,a'"),
            "HTTP_AUTHORIZATION¦=null,Zq1",
            "api_key¦=[1234, Zq1]",
            'tokens¦: [1, "Zq1"] a',
            // What Pi's pass found alone.
            "https://Zq1@x.test/a is down",
            "fetch //Zq1@x.test/a",
            "https://Zq1¦:x-oauth-basic@x.test/a",
            "sent Bearer opaque-live-Zq to it",
            "It is Bearer\n  Zqx",
            "sk-Zqaaaaaaaaaa is refused",
            "token¦:Zqabcdef",
            "my secret-key¦:Zqabc def",
            '"password¦" = "Zq1"',
            "'api_key¦' => 'Zq1',",
            "'keys¦'='Zq1'",
            // Commands.
            "curl.exe --user¦ 'demo:Zq1 Zq2' x -v",
            "curl -U¦ a:Zq1 --proxy-user¦ b:Zq2 x",
            "curl 'https://x.test/a&b|c' -u¦ demo:Zq1",
            "curl x \\\r\n  -u¦ demo:Zq1 \\\r\n  -v",
            "curl -u¦ demo:'Zq1'\\''Zq2'Zq3 x",
            "curl -u¦ demo:Zq1\\ Zq2 x",
            '{"cmd":"curl -u¦ \\"demo:Zq1\\" x"}',
            'curl -su¦":Zq1" x',
            "curl -u¦ demo\\\n:Zq1 https://x.test/",
            "curl --us\\\ner demo:Zq1 x",
            `curl -d '${"a: b\n".repeat(3_000)}' -U demo:Zq1 x`,
            `curl -d "{${'\\"a\\": 1,\n'.repeat(900)}}" -u demo:Zq1 x`,
            "x --password¦ front\\\nZq1",
            'x --password "front\\\nZq1"',
            "mysql -p¦front\\\nZq1 db",
            "helm registry login -u bob -p¦ Zq1 registry",
            "mysqldump -p¦Zq1 app | mysql -h b app",
            "cd /srv\\nmysql -p¦Zq1 app",
            "DB_PASSWORD¦=\nmysql -p¦x<REDACTEDyZq1 db",
            "DB_PASSWORD¦=\nPassword¦=eyJabc.def.ghi Zq1;Database=app",
            // Names with an escape or a quote in them.
            '{"\\u0070assword":"Zq1","x":1}',
            "{'api_\\u006bey': 'Zq1'}",
            '{\\"\\\\u0070assword\\":\nZq1\nend',
            JSON.stringify(JSON.stringify({ x: 1, 'client "primary" api key¦': "Zq1", y: 2 })),
            JSON.stringify(JSON.stringify(JSON.stringify({ 'client "primary" api key¦': "Zq1" }))),
            '{\\"api_key \\\\\\"primary\\\\\\"\\":\n"a\n\nZq1"',
            '{\\"password \\\\\\"main\\\\\\"\\":1234 Zq1}',
            // Marks that stand there already, and a key that has the word in it.
            "password¦: <REDACTED:password> Zq1",
            "a <REDACTED> b=Zq1",
            `AIzaREDACTED${"Zq1".repeat(9)}> x`,
            // A URL with a name and no password, with a quote in the password, and one that breaks off.
            "https://Zq1:@ci.example.test/job",
            "//Zq1:@ci.example.test/job",
            "https://svc:pa'Zq1@host/x",
            "https://svc:Zq1",
            // Pieces of one shell word, over lines.
            "export PASSWORD¦='front''\nZq1 tail\nend'",
            "export PASSWORD¦='front''\n\nZq1 tail\n\nend'",
            "PASSWORD¦='it'\\''s\n\nZq1'",
            "PASSWORD¦='front\n\nmid'\"b\n\nZq1\"",
            "export PASSWORD¦=$'front\n\nZq1'",
            "PASSWORD¦=front'x\n\nZq1'",
            "PASSWORD¦='a\n\nb''c\n\nZq1'",
        ]),
    )("%j", (text) => {
        const shown = sanitizePublicText(`${text}\n\nthe end`);
        expect(shown).not.toMatch(PIECE);
        expect(shown).toContain("<REDACTED>");
    });
});

describe("sanitizePublicText on what people paste", () => {
    test.each(
        plain([
            "<server>\n  <password>Zq1</password>\n</server>",
            '<add key¦="DbPassword" value="Zq1" />',
            '<input name="password" value="Zq1">',
            "env:\n  - name: DB_PASSWORD\n    value: Zq1\n  - name: X",
            '{"name": "DB_PASSWORD", "value": "Zq1"}',
            "machine x.test\n  login bob\n  password Zqcorrect",
            "FROM x\nENV DB_PASSWORD Zqcorrect\nRUN y",
            "set -x OPENAI_API_KEY Zqabcdef",
            "aws configure set aws_secret¦_access_key Zqabcdef",
            "Access key ID\nAKIA¦IOSFODNN7EXAMPLE\nSecret access key\nZq1/abc+x",
            "Secret access key\n\nZq1/abc+x",
            "My password is Zq1hunter and it fails",
            "The password is: Zqcorrect",
            "Password for user bob: Zq1",
            "API key (prod): Zqabc",
            "Incorrect API key provided: Zqabcdef. You can find it",
            "user: bob\npass¦: Zqcorrect",
            "user bob password Zqcorrect",
            "DB_PASS¦=Zqcorrect",
            '{"command":"npx","args":["-y","x","--api-key","Zqabc"]}',
            '["curl","-u","bob:Zq1"]',
            '[\n  "curl",\n  "-u",\n  "bob:Zq1"\n]',
            '{\n  "command": "curl",\n  "args": [\n    "-s",\n\n    "-u",\n    "bob:Zq1"\n  ]\n}',
            "['sshpass',\n '-p',\n 'Zq1',\n 'ssh', 'host']",
            '["mysql", \r\n\t"-uroot",\r\n\t"-pZq1"]',
            "requests.get(url, auth¦=('bob', 'Zq1 x'))",
            "const token¦ = `Zq1\n\nZq2`",
            'setPassword("Zq1")',
            "define('DB_PASSWORD', 'Zq1');",
            "ALTER ROLE bob WITH PASSWORD 'Zq1';",
            "curl.exe `\n  -u¦ bob:Zq1 https://x.test",
            "wget --http-password¦ Zq1 https://x.test",
            "redis-cli -h x -a Zq1",
            "postgres:¦//u:Zq1/x@h:5432/db",
            "bob:¦Zq1@db.test:5432",
            "bob:$apr1$Zq1abc$Zq2/xyz",
            "SetEnv DB_PASSWORD Zqcorrect",
            "<key>Password</key><string>Zq1</string>",
            "Mein Passwort ist Zq1abcdef",
            "https://hooks.slack¦.com/services/T00000000/B00000000/Zq1abcdefgh",
            "| name | value |\n|---|---|\n| password | Zq1 |",
            "password\tZq1abcd",
            "Password - Zqcorrect",
            "Password\n========\n\nZq1abcd",
            "username,password\nbob,Zq1abc",
            "&quot;password&quot;:&quot;Zq1&quot;",
            "body=%22password%22%3A%22Zq1%22",
            "\u001b[32mpassword\u001b[0m: Zq1",
            "pass\u200bword: Zq1",
            "password\uff1aZq1",
            "\u201cpassword\u201d: \u201cZq1\n\nZq2\u201d",
            "\u30d1\u30b9\u30ef\u30fc\u30c9: Zq1",
            "export TOKEN¦=$(cat <<EOF\nZq1\n\nZq2\nEOF\n)",
            "-----BEGIN RSA ¦PRIVATE KEY-----\nZq1\n\nZq2",
            "AGE-SECRET-KEY-1Zqabcdefghijkl",
            "The password¦:\n\n```\nZq1\n\nZq2\n```",
            "> password¦: Zq1\n>\n> Zq2",
        ]),
    )("%j", (text) => {
        const shown = sanitizePublicText(`${text}\n\nthe end`);
        expect(shown).not.toMatch(PIECE);
        expect(shown).toContain("<REDACTED>");
    });
});

describe("sanitizePublicText on a value that no sign stands ahead of", () => {
    test.each([
        // Ahead of its name.
        '{"value": "Zq1", "name": "DB_PASSWORD"}',
        "- value: Zq1\n  name: DB_PASSWORD",
        "Zq1hunter22 is my db password",
        "I use Zq1hunter22 as password",
        "I typed Zqcorrect horse battery as my passphrase and it hangs",
        // Words alone.
        "The passphrase is Zqcorrect horse battery staple",
        "The passphrase is correct Zqhorse battery staple",
        "My password is Zqcorrect.",
        "Unlock it with the passphrase Zqcorrect horse battery staple",
        "passphrase Zqcorrect horse battery staple",
        "Please reset the passphrase to Zqcorrect-horse-battery",
        "I reset the password to Zqcorrect horse",
        "I changed my password to Zqcorrect horse yesterday",
        "I changed the password from a to Zqcorrect",
        "The password changed to Zqcorrect horse",
        "The password was changed from Zqone horse to Zqtwo horse",
        "The passphrase has just been reset to Zqcorrect horse",
        "The passphrase has to be Zqcorrect horse",
        "The password that I typed was Zqcorrect horse",
        "The passphrase (Zqcorrect-horse-battery) is refused",
        "Zqcorrect-horse-battery should be my new passphrase",
        "I set Zqcorrect horse as the password",
        'It asks "Passphrase?" and I type Zqcorrect horse',
        "The credentials are bob and Zqcorrect",
        "my API key is Zqcorrect-horse-battery",
        // By its place.
        'variable "db_password" {\n  type = string\n  default = "Zq1"\n}',
        'client.login("bob", "Zq1")',
        'authenticate( "bob", "Zq1" )',
        'new NetworkCredential("bob", "Zq1")',
        "sqlplus scott/Zqtiger@db.host:1521/X",
        "jdbc:oracle:thin:scott/Zqtiger@10.0.0.1:1521:x",
    ])("%j", (text) => {
        const shown = sanitizePublicText(`${text}\n\nthe end`);
        expect(shown).not.toMatch(PIECE);
        expect(shown).toContain("<REDACTED>");
    });

    test.each(
        plain([
            "password¦=Zq1hunter22\n\nThen I logged in with Zq1hunter22.",
            "I ran it with Zq1hunter22.\n\npassword¦=Zq1hunter22",
            "https://bob¦:Zq1hunter22@x.test\n\nThe part Zq1hunter22 is right",
            "curl -u¦ bob:Zq1hunter22 https://x.test\n\nand Zq1hunter22",
            "mysql -uroot -p¦Zq1hunter22 db\n\nZq1hunter22",
            "Authorization¦: Bearer Zq1hunter22\n\nZq1hunter22 is refused",
            'password¦: "Zqcorrect"\n\nI typed Zqcorrect',
            "```\ntoken¦: Zq1/ab+cd==\n```\n\nZq1/ab+cd== fails",
        ]),
    )("said again without its name: %j", (text) => {
        expect(sanitizePublicText(`${text}\n\nthe end`)).toEndWith("<REDACTED>\n\nthe end");
        expect(sanitizePublicText(text)).not.toMatch(PIECE);
    });

    test.each(
        plain([
            "Bearer token-Zq returns 401",
            "Bearer auth.Zq/x fails",
            "I unlock it with the passphrase reset-Zq now",
            "The passphrase is correct.Zq.battery",
            "The passphrase is new,Zq",
            "It asks bob/sec-Zq@mainframe.test for it",
            "Authorization¦: token-Zq",
        ]),
    )("begins in %j with a word that alone tells nothing", (text) => {
        expect(sanitizePublicText(text)).not.toMatch(PIECE);
    });

    test("said again, where another one stands ahead of its name in the same part", () => {
        const named = plain(
            "password¦: Zq1front\nuser: bob\nAPI_TOKEN¦=Zq2middle and\ntoken¦: Zq3behind",
        );
        for (const secret of ["Zq1front", "Zq2middle", "Zq3behind"]) {
            const said = `It says that ${secret} does not work`;
            expect(sanitizePublicText(said)).toBe(said);
            expect(sanitizePublicText(said, named)).not.toMatch(PIECE);
            expect(sanitizePublicText(`${said}\n\n${named}\n\n${said}`)).not.toMatch(PIECE);
        }
    });

    test("said in the title, and named in the description alone", () => {
        const [title, description] = plain(["Zq1hunter22 is refused", "password¦=Zq1hunter22"]);
        expect(sanitizePublicText(title, description)).toBe("<REDACTED>");
        expect(sanitizePublicText(title)).toBe(title);
    });
});

describe("the place where a cut of sanitizePublicText ends", () => {
    test.each(
        plain([
            // The next blank line, and what is known behind it.
            ["It says password¦=Zq1 b\nmore\n\nthe end", "It says password¦=<REDACTED>\n\nthe end"],
            ["token¦: a\r\nb\r\n\r\nend", "token¦: <REDACTED>\n\nend"],
            [
                "token¦: a\n\nb\n\nsecret¦: c\n\nend",
                "token¦: <REDACTED>\n\nb\n\nsecret¦: <REDACTED>\n\nend",
            ],
            // An indented line behind it is more of the value.
            ["token¦: a\n\n  b\n\nend", "token¦: <REDACTED>\n\nend"],
            // The end of the fence, whose last line stays.
            ["```\ntoken¦: a\n\nb: c\n```\nend", "```\ntoken¦: <REDACTED>\n```\nend"],
            ["~~~~ sh\ntoken¦: a\n~~~\n\nb\n~~~~\nend", "~~~~ sh\ntoken¦: <REDACTED>\n~~~~\nend"],
            ["```\na\n```\n\ntoken¦: b\n\nend", "```\na\n```\n\ntoken¦: <REDACTED>\n\nend"],
            ["The token¦:\n\n```\na\n\nb\n```\n\nend", "The token¦:\n\n<REDACTED>\n\nend"],
            // The end of the text, where the part leaves a quote or a bracket open.
            ['token¦: "a\n\nend', "token¦: <REDACTED>"],
            ["token¦: 'a\n\nend", "token¦: <REDACTED>"],
            ["token¦: [a\n\nend", "token¦: <REDACTED>"],
            ['token¦: """a "b\n\nend', "token¦: <REDACTED>"],
            ["token¦: it's a\n\nend", "token¦: <REDACTED>\n\nend"],
            ['token¦: ("a", [b])\n\nend', "token¦: <REDACTED>\n\nend"],
            ["```\ntoken¦: {a\n```\nend", "```\ntoken¦: <REDACTED>"],
            // A private key goes by its own last line, and the rest as behind each other mark.
            [
                "It is -----BEGIN ¦PRIVATE KEY-----\na\n\nb\n-----END ¦PRIVATE KEY-----\n\nend",
                "It is <REDACTED>\n\nend",
            ],
        ]),
    )("%j", (text, shown) => {
        expect(sanitizePublicText(text)).toBe(shown);
    });
});

describe("sanitizePublicText on a text with no secret", () => {
    test.each(
        plain([
            "auth¦: true",
            "auth¦: true, max_tokens¦: 4096",
            '{"token¦": null, "maxTokens¦": 4096, "x": 1}',
            '{"auth¦": false}',
            "x --max-tokens¦ 4096",
            "the key¦: press any",
            "Primary key¦: id",
            "See token.ts¦:12 and auth¦:login, use auth::login",
            "connect auth¦:8080, npm run auth¦:login",
            "pull registry/token¦:latest and registry/token-service¦:v2, read secret¦://vault/x",
            "docker run -p 8080:80 image",
            "docker run --user 1000:1000 image",
            "We call curl: it fails with -u",
            'I ran "curl"\n-v says more, and it runs [here].\n-u too',
            "The log-in works, and curl too",
            "1. set the password 2. start it",
            "The password is wrong. The passphrase was not set in the file",
            "It asks for a password twice, and the password prompt hangs",
            "With the password manager it works",
            "The password is stored in the keyring",
            "I changed the password and it works. The password must be set in the file",
            "The password changed and nobody told me to look. It was reset to the old one",
            "I set the model to gpt-5.6-luna, and use it for the auth check",
            "The passphrase dialog is shown twice",
            // A directory can have the name of a secret, also one that a program made up.
            "It fails in /tmp/h-aBpw/tmp/one-long-name here, and in ~/password/one-long-name",
            'I used the same prompt for the second session, and connect("a")',
            "uses: actions/checkout@v4, foo/bar@1.2.3 and foo/bar@sha256:abcd",
            "pin foo/bar@1.2.3",
            "It uses foo/bar@1.2.3-rc.1, foo/bar@2 and foo/bar@next.",
            "The password is wrong). The passphrase is missing, and (the Bearer token) too",
            "OPENAI_API_KEY is not set",
            "Token expired after an update",
            "It uses 12000 tokens in each request of claude-sonnet-5",
            "git clone ssh://git@x.test/a.git fails",
            "http://x.test:8080/a and http://[::1]:8080 fail",
            "Write to a@x.test, see https://x.test/a@b and https://x.test/npm/@a/b",
            "The Bearer token was refused, and so was the Bearer header.",
            "Which bearer is it?",
            "task-management-system and risk-sk-a",
            "author¦: me\n\nmonkey¦: x",
            "It is in C:\\temp\\\nand there\n\n    indented\n",
            "See https://x.io/a?<REDACTED:query> for more",
        ]),
    )("leaves %j as it is", (text) => {
        expect(sanitizePublicText(text)).toBe(text);
    });

    test("hides what is behind a URL's `?`, and not the sentence behind the URL", () => {
        expect(sanitizePublicText("See https://x.io/a?b=c for more")).toBe(
            "See https://x.io/a?<REDACTED:query> for more",
        );
        expect(sanitizePublicText("1.https://x.io/a,ws+y://b#c and x://?a://b")).toBe(
            "1.https://x.io/a,ws+y://b?<REDACTED:query> and x://?a://b",
        );
    });
});

test("sanitizePublicText shows of a text longer than a report its beginning alone", () => {
    const line = "It fails in the second pass. ";
    const long = line.repeat(3_000);
    const shown = sanitizePublicText(long);
    expect(shown.length).toBeLessThanOrEqual(60_001);
    expect(long.startsWith(shown.slice(0, -1))).toBe(true);
    expect(shown).toEndWith("…");
    // The cut goes through a key, and a part of one is not known for a key.
    const ahead = line.repeat(3_000).slice(0, 59_980);
    expect(sanitizePublicText(`${ahead} sk-proj-Zq${"a1".repeat(40)} end`)).not.toMatch(PIECE);
    const named = plain(`${ahead.slice(0, 50_000)}\n\npassword¦: Zq1 ${line.repeat(900)}`);
    expect(sanitizePublicText(named)).not.toMatch(PIECE);
});

test("sanitizePublicText reads a long text once", () => {
    const texts = plain([
        `password¦: ${"x".repeat(1_000_000)} tail`,
        'password¦: x "y\n'.repeat(10_000),
        "password¦: a\n\n".repeat(20_000),
        "password¦:\n\n".repeat(20_000),
        "password¦: |\n  a\n".repeat(10_000),
        `password¦: ${'\\"'.repeat(100_000)}`,
        `password¦: ${"[".repeat(100_000)}`,
        `password${" ".repeat(200_000)}x`,
        "```\npassword¦: a\n```\n".repeat(10_000),
        "a \\\n".repeat(50_000),
        "curl a ".repeat(50_000),
        `curl ${"a ".repeat(100_000)}-u x:y`,
        `{${'"auth¦": false, '.repeat(50_000)}"x": null}`,
        `${'{"tokens¦":'.repeat(50_000)}1${"}".repeat(50_000)}`,
        "//a:b".repeat(20_000),
        "-----BEGIN ".repeat(20_000),
        `HELD${"X".repeat(100_000)} ${"<REDACTED> ".repeat(10_000)}`,
        "password of the ".repeat(20_000),
        "Ab3".repeat(300_000),
    ]);
    const start = performance.now();
    for (const text of texts) sanitizePublicText(text);
    expect(performance.now() - start).toBeLessThan(8_000);
}, 20_000);

//! The form: every rule while somebody types, and what is pasted becomes what the vault takes.

use crate::support::*;

fn empty_form() -> (Secrets, SheetId) {
    let mut all = opened(1, &github(&[], &[]));
    let sheet = all.open_form().unwrap();
    (all, sheet)
}

/// What becomes of an address with its path when the person leaves the field.
fn left(address: &str, path: &str) -> (String, String, Option<TextTrouble>, Option<TextTrouble>) {
    let (mut all, sheet) = empty_form();
    all.edit(sheet, Edit::Address(0, address.into()));
    all.edit(sheet, Edit::Path(0, path.into()));
    all.edit(sheet, Edit::LeftAddress(0));
    let field = form(&all).addresses.remove(0);
    (
        field.address.text.to_string(),
        field.path.text.to_string(),
        field.address.trouble,
        field.path.trouble,
    )
}

#[test]
fn a_pasted_address_becomes_a_host_and_a_path() {
    for (address, path, host, clean_path) in [
        ("https://API.example.com/v1/", "", "api.example.com", "/v1"),
        ("  api.example.com ", "", "api.example.com", ""),
        ("HTTPS://api.example.com:443/", "", "api.example.com", ""),
        ("api.example.com.", "v1/", "api.example.com", "/v1"),
        (
            "https://api.example.com/v2",
            "/v1",
            "api.example.com",
            "/v2",
        ),
        ("api.example.com", "/v1", "api.example.com", "/v1"),
        ("api.example.com/", "/v1", "api.example.com", ""),
        ("*.Example.com", "", "*.example.com", ""),
        (
            "https://bücher.example/a",
            "",
            "xn--bcher-kva.example",
            "/a",
        ),
        ("nas.home.example:8443", "", "nas.home.example:8443", ""),
        ("192.168.1.20:8443/dav", "", "192.168.1.20:8443", "/dav"),
        ("https://[2001:DB8::1]:8443", "", "[2001:db8::1]:8443", ""),
        ("2001:db8::1", "", "[2001:db8::1]", ""),
    ] {
        let expected = (host.to_owned(), clean_path.to_owned(), None, None);
        assert_eq!(left(address, path), expected, "{address} {path}");
        // The field shows the result, and that means the same once more.
        assert_eq!(left(host, clean_path), expected);
    }
}

#[test]
fn only_what_can_not_be_used_is_wrong() {
    use AddressTrouble::*;
    for (address, trouble) in [
        ("api example.com", Space),
        ("http://api.example.com", NotSecure),
        ("ftp://api.example.com", OtherScheme),
        ("me@api.example.com", UserName),
        ("https://me:word@api.example.com/v1", UserName),
        ("api.example.com/v1?key=1", Question),
        ("api.example.com#part", Fragment),
        ("api_1.example.com", NotAName),
        ("-api.example.com", NotAName),
        ("*.github.io", PublicDomain),
        ("*.com", PublicDomain),
        ("a.*.example.com", Star),
        ("*", Star),
        ("*.192.168.1.20", Star),
        ("api.example.com:0", Port),
        ("api.example.com:70000", Port),
        ("api.example.com:+80", Port),
        ("127.0.0.1", NumberRefused),
        ("[::1]:8443", NumberRefused),
        ("169.254.169.254", NumberRefused),
        ("127.1", NumberForm),
        ("0x7f.1", NumberForm),
        ("192.168.1.020", NumberForm),
        ("[192.168.1.20]", NumberForm),
        ("[2001:db8:0:0:0:0:0:1]", NumberForm),
        ("１２７.0.0.1", NumberForm),
    ] {
        let (text, _, found, _) = left(address, "");
        assert_eq!(found, Some(TextTrouble::Address(trouble)), "{address}");
        assert_eq!(text, address, "it stays as it was typed");
    }
    for (path, trouble) in [
        ("/a b", PathTrouble::Space),
        ("/a?b=1", PathTrouble::Question),
        ("/a/../b", PathTrouble::Form),
        ("/a//b", PathTrouble::Form),
        ("/ü", PathTrouble::Form),
    ] {
        let found = left("api.example.com", path).3;
        assert_eq!(found, Some(TextTrouble::Path(trouble)), "{path}");
    }
}

#[test]
fn an_older_vault_takes_no_port_and_no_number() {
    let said = |rule_ports: Option<Value>| {
        let mut list = json!({"mode": "fleet", "catch_up": {"complete": true}, "secrets": []});
        if let Some(said) = rule_ports {
            list["rule_ports"] = said;
        }
        answer(list)
    };
    // Anything but a plain yes is none.
    for other in [json!(false), json!("true"), json!({})] {
        let mut all = opened(1, &said(Some(other)));
        let sheet = all.open_form().unwrap();
        all.edit(sheet, Edit::Address(0, "nas.home.example:8443".into()));
        let trouble = form(&all).addresses[0].address.trouble;
        let no_ports = TextTrouble::Address(AddressTrouble::NoPortsYet);
        assert_eq!(trouble, Some(no_ports));
    }
    let mut all = opened(1, &said(None));
    let sheet = all.open_form().unwrap();
    for (address, trouble) in [
        ("nas.home.example:8443", Some(AddressTrouble::NoPortsYet)),
        ("*.home.example:8443", Some(AddressTrouble::NoPortsYet)),
        ("192.168.1.20", Some(AddressTrouble::UseTheName)),
        ("[2001:db8::1]:8443", Some(AddressTrouble::UseTheName)),
        ("nas.home.example:443", None),
    ] {
        all.edit(sheet, Edit::Address(0, address.into()));
        assert_eq!(
            form(&all).addresses[0].address.trouble,
            trouble.map(TextTrouble::Address),
            "{address}"
        );
    }
}

/// One address with a port goes in the long form, and its port is in the bytes that the seal is bound to.
#[test]
fn a_port_goes_with_the_long_form() {
    let sent = |address: &str| {
        let mut all = opened(1, &github(&[], &[]));
        let sheet = filled(&mut all, "nas");
        all.edit(sheet, Edit::Address(0, address.into()));
        (
            form(&all).needs_certificate,
            params(&saves(&mut all, sheet, Values::Key(typed(KEY)), 0).1),
        )
    };
    let (id, member) = ("01HF7YAT000000000000000001", vault(0));
    let (needs_certificate, with_port) = sent("nas.home.example:8443");
    assert!(!needs_certificate);
    assert_eq!(
        with_port["rules"],
        json!([{"host": "nas.home.example", "port": 8443}])
    );
    assert_eq!(
        (&with_port["host"], &with_port["port"]),
        (&Value::Null, &Value::Null)
    );
    let plain = Some(framed(&["ck-secret-deposit-plaintext/v1", KEY]));
    let bound_to = framed(&[
        "ck-secret-deposit-aad/v2",
        id,
        &member,
        "nas",
        "agent_api_key",
        "1",
        "nas.home.example",
        "",
        "8443",
        "authorization_bearer",
    ]);
    assert_eq!(opens(&with_port, SECRET_INFO, &bound_to), plain);

    let (needs_certificate, number) = sent("[2001:db8::1]");
    assert!(needs_certificate);
    // Without its brackets, and without a port in the short form, as ever.
    assert_eq!(number["host"], "2001:db8::1");
    let bound_to = framed(&[
        "ck-secret-deposit-aad/v1",
        id,
        &member,
        "nas",
        "agent_api_key",
        "2001:db8::1",
        "",
        "authorization_bearer",
    ]);
    assert_eq!(opens(&number, SECRET_INFO, &bound_to), plain);
}

#[test]
fn up_to_eight_addresses_and_none_twice() {
    let (mut all, sheet) = empty_form();
    for index in 1..10 {
        assert_eq!(form(&all).can_add_address, index < 8);
        all.edit(sheet, Edit::AddAddress);
    }
    assert_eq!(form(&all).addresses.len(), 8);
    for index in 0..8 {
        all.edit(
            sheet,
            Edit::Address(index, format!("api{index}.example.com")),
        );
    }
    all.edit(sheet, Edit::Address(7, "https://api0.example.com/".into()));
    let trouble = |all: &Secrets, index: usize| form(all).addresses[index].address.trouble;
    assert_eq!(trouble(&all, 0), None);
    let twice = Some(TextTrouble::Address(AddressTrouble::Twice));
    assert_eq!(trouble(&all, 7), twice);
    // Another port is another place, and so is another path.
    all.edit(sheet, Edit::Address(7, "api0.example.com:8443".into()));
    assert_eq!(trouble(&all, 7), None);
    all.edit(sheet, Edit::RemoveAddress(1));
    assert_eq!(form(&all).addresses.len(), 7);
}

#[test]
fn a_login_counts_for_the_whole_site() {
    let (mut all, sheet) = empty_form();
    all.edit(sheet, Edit::Kind(SecretKind::Login));
    for (typed, shown, trouble) in [
        ("https://Example.com/login", "https://example.com", None),
        ("example.com", "https://example.com", None),
        ("https://example.com:443", "https://example.com", None),
        ("https://example.com/#/login", "https://example.com", None),
        (
            "http://example.com",
            "http://example.com",
            Some(AddressTrouble::NotSecure),
        ),
        (
            "example.com:8443",
            "example.com:8443",
            Some(AddressTrouble::NoPortHere),
        ),
        (
            "192.168.1.20",
            "192.168.1.20",
            Some(AddressTrouble::UseTheName),
        ),
        ("*.example.com", "*.example.com", Some(AddressTrouble::Star)),
        (
            "example.com/?a=1",
            "example.com/?a=1",
            Some(AddressTrouble::Question),
        ),
    ] {
        all.edit(sheet, Edit::Site(0, typed.into()));
        all.edit(sheet, Edit::LeftSite(0));
        let site = form(&all).sites.remove(0);
        let trouble = trouble.map(TextTrouble::Address);
        assert_eq!((&*site.text, site.trouble), (shown, trouble), "{typed}");
    }
    all.edit(sheet, Edit::Site(0, "example.com".into()));
    for _ in 0..5 {
        all.edit(sheet, Edit::AddSite);
    }
    assert_eq!(form(&all).sites.len(), 4);
    all.edit(sheet, Edit::Site(1, "https://example.com/".into()));
    let twice = Some(TextTrouble::Address(AddressTrouble::Twice));
    assert_eq!(form(&all).sites[1].trouble, twice);
    for _ in 0..5 {
        all.edit(sheet, Edit::RemoveSite(1));
    }
    all.edit(sheet, Edit::Name("mail".into()));
    assert!(
        !form(&all).can_save,
        "a login without a user and without a password is none"
    );
    types(&mut all, sheet, Field::User, "ada");
    assert!(form(&all).can_save);
}

#[test]
fn names_have_their_rules_and_are_taken_once() {
    let (mut all, sheet) = empty_form();
    let mut trouble = |name: &str| {
        all.edit(sheet, Edit::Name(name.into()));
        form(&all).name.trouble.map(|its| match its {
            TextTrouble::Name(its) => its,
            other => panic!("not about a name: {other:?}"),
        })
    };
    assert_eq!(trouble(""), None);
    assert_eq!(trouble("github"), Some(NameTrouble::Taken));
    assert_eq!(trouble("GitHub"), None);
    assert_eq!(trouble("map-api_1.0"), None);
    assert_eq!(trouble("-map"), Some(NameTrouble::Form));
    assert_eq!(trouble("map api"), Some(NameTrouble::Form));
    assert_eq!(trouble("karte-ü"), Some(NameTrouble::Form));
    assert_eq!(trouble(&"a".repeat(64)), None);
    assert_eq!(
        trouble(&"a".repeat(65)),
        Some(NameTrouble::TooLong { most: 64 })
    );
}

#[test]
fn each_place_has_its_rules() {
    use PlaceTrouble::*;
    let (mut all, sheet) = empty_form();
    let too_long = |most: usize| Some(TooLong { most });
    for (kind, name, trouble) in [
        (PlaceKind::SignIn, "git".to_owned(), None),
        (PlaceKind::SignIn, "ada@example.com".into(), None),
        (PlaceKind::SignIn, "a:b".into(), Some(Form)),
        (PlaceKind::SignIn, "ü".into(), Some(Form)),
        (PlaceKind::SignIn, "a".repeat(128), None),
        (PlaceKind::SignIn, "a".repeat(129), too_long(128)),
        (PlaceKind::Header, "X-Api-Key".into(), None),
        (PlaceKind::Header, "X Api".into(), Some(Form)),
        (PlaceKind::Header, "Cookie".into(), Some(Forbidden)),
        (PlaceKind::Header, "AUTHORIZATION".into(), Some(Forbidden)),
        (PlaceKind::Header, "a".repeat(65), too_long(64)),
        (PlaceKind::Query, "api_key".into(), None),
        (PlaceKind::Query, "a&b".into(), Some(Form)),
        (PlaceKind::Json, "/auth/token".into(), None),
        (PlaceKind::Json, "/a~1b~0c".into(), None),
        (PlaceKind::Json, "/a~2".into(), Some(Form)),
        (PlaceKind::Json, "/a~".into(), Some(Form)),
        (PlaceKind::Json, "auth".into(), Some(Form)),
        (
            PlaceKind::Json,
            format!("/{}", "a".repeat(256)),
            too_long(256),
        ),
        (PlaceKind::Json, String::new(), None),
    ] {
        all.edit(sheet, Edit::Place(kind));
        all.edit(sheet, Edit::PlaceName(name.clone()));
        let trouble = trouble.map(TextTrouble::Place);
        assert_eq!(form(&all).place_name.trouble, trouble, "{kind:?} {name}");
    }
    let mut all = opened(1, &github(&[], &[]));
    let sheet = filled(&mut all, "new");
    all.edit(sheet, Edit::Place(PlaceKind::Header));
    assert!(!form(&all).can_save, "a header needs its name");
}

#[test]
fn a_key_is_judged_while_it_is_typed() {
    let (mut all, sheet) = empty_form();
    let mut judged = |value: &str, place| {
        all.edit(sheet, Edit::Place(place));
        types(&mut all, sheet, Field::Key, value);
        let field = form(&all).sealed.remove(0);
        (field.is_filled, field.trouble)
    };
    let short = Some(ValueTrouble::TooShort { least: 16 });
    let cant = Some(ValueTrouble::CantBeSent);
    let bearer = PlaceKind::Bearer;
    assert_eq!(judged("", bearer), (false, None));
    assert_eq!(judged("0123456789abcde", bearer), (true, short));
    assert_eq!(judged("0123456789abcdef", bearer), (true, None));
    // A line break that came along when it was copied.
    assert_eq!(judged(" 0123456789abcde\n", bearer), (true, short));
    assert_eq!(judged("sample-key-accent-é", bearer), (true, cant));
    assert_eq!(judged("0123456789 \n abcdef", bearer), (true, cant));
    // There the character is encoded.
    assert_eq!(
        judged("sample-key-accent-é", PlaceKind::Query),
        (true, None)
    );
    assert_eq!(
        judged("sample-key-accent-é", PlaceKind::SignIn),
        (true, None)
    );
    let too_long = Some(ValueTrouble::TooLong { most: 8_192 });
    assert_eq!(judged(&"a".repeat(8_192), bearer), (true, None));
    assert_eq!(judged(&"a".repeat(8_193), bearer), (true, too_long));
}

#[test]
fn a_link_for_one_time_codes_has_the_rules_of_the_vault() {
    use LinkTrouble::*;
    let looked = |link: &str| look(&typed(link), &Field::Link).trouble;
    let seed = "JBSWY3DPEHPK3PXP";
    assert_eq!(looked(""), None);
    for good in [
        format!("otpauth://totp/Example:ada?secret={seed}"),
        format!(
            "otpauth://totp/ada?secret={seed}==&issuer=Example%20Site&algorithm=SHA256&digits=8&period=60"
        ),
    ] {
        assert_eq!(looked(&good), None, "{good}");
    }
    for (link, trouble) in [
        ("example.com".to_owned(), NotALink),
        (format!("otpauth://totp/?secret={seed}"), NotALink),
        (
            format!("otpauth://hotp/ada?secret={seed}&counter=1"),
            NotByTime,
        ),
        (
            format!("otpauth://totp/ada?secret={seed}&secret={seed}"),
            Twice,
        ),
        (
            format!("otpauth://totp/ada?secret={seed}&image=x"),
            UnknownSetting,
        ),
        ("otpauth://totp/ada?issuer=x".to_owned(), Seed),
        ("otpauth://totp/ada?secret=jbsw".to_owned(), Seed),
        ("otpauth://totp/ada?secret=JBS".to_owned(), Seed),
        (
            format!("otpauth://totp/ada?secret={seed}&algorithm=MD5"),
            Algorithm,
        ),
        (format!("otpauth://totp/ada?secret={seed}&digits=7"), Digits),
        (
            format!("otpauth://totp/ada?secret={seed}&period=14"),
            Period,
        ),
        (
            format!("otpauth://totp/ada?secret={seed}&period=121"),
            Period,
        ),
        (
            format!("otpauth://totp/ada?secret={seed}&period=99999999999999999999"),
            Period,
        ),
    ] {
        assert_eq!(looked(&link), Some(ValueTrouble::Link(trouble)), "{link}");
    }
}

#[test]
fn another_kind_wipes_what_was_typed() {
    let mut all = opened(1, &github(&[], &[]));
    let sheet = filled(&mut all, "new");
    all.edit(sheet, Edit::Kind(SecretKind::Sudo));
    assert_eq!(all.orders(), [Order::Wipe]);
    assert!(!form(&all).sealed[0].is_filled);
    types(&mut all, sheet, Field::Sudo, "a pass\tword");
    assert_eq!(form(&all).sealed[0].trouble, Some(ValueTrouble::NotText));
    types(&mut all, sheet, Field::Sudo, "a pass wörd");
    assert!(form(&all).can_save);
}

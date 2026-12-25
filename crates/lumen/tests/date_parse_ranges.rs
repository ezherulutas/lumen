use lumen::{bytecode::Tier, Completion, Engine};

#[test]
fn dates_that_do_not_exist_are_invalid() {
    let source = r#"
        function same(text, expected) {
            for (const actual of [Date.parse(text), new Date(text).getTime()]) {
                if (!Object.is(actual, expected)) throw new Error(`${text}: got ${actual}, expected ${expected}`);
            }
        }
        for (const text of [
            '2026-13-01', '2026-00-01', '2026-01-32', '2026-01-00',
            '2026-01-01T25:00:00Z', '2026-01-01T24:00:01Z', '2026-01-01T10:60:00Z', '2026-01-01T10:00:60Z',
            '2026-01-01T10:00:00+24:00', '2026-01-01T10:00:00+01:60',
            '2026-01-01T10:00:00+02:', '2026-01-01T24:00:00.0001Z',
            'Thu, 00 Jan 2026 10:00:00 GMT', 'Thu, 01 Jan 2026 25:00:00 GMT', 'Thu, 01 Jan 2026 10:60:00 GMT',
            'Thu, 01 Jan 2026 10:00:00 +0160', 'Thu, 01 Jan 2026 10:00:00 +2400', '14 Sep 275760 00:00:00 GMT',
            '01 Jan 1000000000 00:00:00 GMT', '01 Jan 9223372036854775807 00:00:00 GMT',
            '01 Jan 1970 9223372036854775808:00:00 GMT', '01 Jan 1970 +9223372036854775808:00:00 GMT',
            '01 Jan 1970 -9223372036854775809:00:00 GMT', '01 Jan 1970 00:00:00 +100:00',
            '01 Jan 1970 -5:00:00 GMT', '584556019-01-01 00:00:00',
        ]) same(text, NaN);

        const ten = Date.UTC(2026, 0, 1, 10);
        same('2026-01-01T10:00:00Z', ten);
        same('2026-01-01T24:00:00Z', Date.UTC(2026, 0, 2));
        same('2026-01-01T10:00:00+23:59', ten - (23 * 60 + 59) * 60000);
        'passed'
    "#;
    for tier in [Tier::Interp, Tier::Bytecode, Tier::Jit] {
        let mut engine = Engine::new();
        engine.set_tier(tier);
        engine.set_tier_threshold(0);
        match engine.eval(source, false).unwrap() {
            Completion::Value(value) => assert_eq!(value, "passed", "{tier:?}"),
            Completion::Throw { name, message } => panic!("{tier:?}: {name}: {message}"),
        }
    }
}

#[test]
fn mail_dates_keep_their_zone_and_half_of_the_day() {
    let source = r#"
        function same(text, expected) {
            for (const actual of [Date.parse(text), new Date(text).getTime()]) {
                if (!Object.is(actual, expected)) throw new Error(`${text}: got ${actual}, expected ${expected}`);
            }
        }
        const hour = 3600000;
        const ten = Date.UTC(2026, 0, 1, 10);
        same('01 Jan 2026 10:xx:00 GMT', NaN);
        same('01 Jan 2026 10:00:xx GMT', NaN);
        same('01 Jan 2026 10:00 GMT', ten);
        // The whole offset is read, with minutes or without.
        same('01 Jan 2026 10:00:00 +02:xx', NaN);
        same('01 Jan 2026 10:00:00 +02', ten - 2 * hour);
        same('01 Jan 2026 10:00:00 -530', ten + 5.5 * hour);
        same('01 Jan 2026 10:00:00 +2', ten - 2 * hour);
        same('01 Jan 2026 10:00:00 +05:30', ten - 5.5 * hour);
        same('01 Jan 2026 10:00:00 GMT-6', ten + 6 * hour);
        same('01 Jan 2026 10:00:00 UTC+02:00', ten - 2 * hour);
        same('01 Jan 2026 UTC +0200', ten - 12 * hour);
        same('01 Jan 2026 10:00:00 GMT;', ten);
        same('"Thu, 01 Jan 2026 10:00:00 GMT"', ten);
        same('Thursday - January 1, 2026 0:30 AM', ten - 9.5 * hour);
        same('Jan 1, 2026 0:30 PM', ten + 2.5 * hour);
        for (const text of [
            '01 Jan 2026 10:00:00 +', '01 Jan 2026 10:00:00 +0x', '01 Jan 2026 10:00:00 +02:60',
            '01 Jan 2026 10:00:00 +24', '01 Jan 2026 10:00:00 +00200', '01 Jan 2026 10:00:00 +1\u20ac',
            '2026-01-01 10:00+1\u20ac', '01 Jan 2026 10:00:00 GMT+0100x',
            // A zone that isn't known and a number that is left over aren't ignored either.
            '01 Jan 2026 10:00:00 CET', '01 Jan 2026 10:00 11:00', '01 Jan 2026 10 00 00 GMT',
            '01 Jan 2026 10:00:00,012 GMT', '02 Jan +0100', '01 Jan 2026 +0100',
            '01 Jan GMT -0500', '01 Jan 2026 10:00:00, +0200',
            '01 Jan 2026 10:00:00 +0200)', '01 Jan 2026 10:00:00(PST)', 'GMT+2 01 Jan 2026 10:00',
            '01 Jan -1 00:00:00 GMT', '01 Jan -0000 00:00:00 GMT',
        ]) same(text, NaN);
        // A zone before the numbers says nothing, as any other word there.
        same('PST 01 Jan 2026 10:00', ten);
        same('GMT 01 Jan 2026 10:00:00 +0200', ten - 2 * hour);
        same('Thu, 01 Jan 2026 10:00:00 GMT', ten);
        same('Thu, 01 Jan 2026 10:00:00 +0200', ten - 2 * hour);
        same('Thu, 01 Jan 2026 10:00:00 -0530', ten + 5.5 * hour);
        same('Thu, 01 Jan 2026 10:00:00 EST', ten + 5 * hour);
        same('Thu, 01 Jan 2026 10:00:00 PDT', ten + 7 * hour);
        same('Thu, 01 Jan 26 10:00:00 GMT', ten);
        same('Fri, 01 Jan 99 10:00:00 GMT', Date.UTC(1999, 0, 1, 10));
        same('Thu, 01 Jan 2026 10:00:00 GMT (PST)', ten);
        same('Thu, 01 Jan 2026 10:00:00 -0800 (a (PDT) comment)', ten + 8 * hour);
        // As in V8, a backslash doesn't keep a comment open or closed.
        same('Thu, 01 Jan 2026 10:00:00 GMT (\\) PST)', NaN);
        same('Thu, 01 Jan 2026 10:00:00 (\\() PST', ten);
        same('01 Jan -0001 00:00:00 GMT', Date.UTC(-1, 0, 1));
        same('Thu, 01 Jan 026 10:00:00 GMT', ten);
        same('Thu, 01 Jan 00026 10:00:00 GMT', ten);
        same('Jan/ 1, 2026 10:00:00 \0 PST', ten);
        same('01 Jan 100 00:00:00 GMT', Date.UTC(100, 0, 1));
        same('Jan 1, 2026 10:00:00 PM GMT', ten + 12 * hour);
        same('Jan 1, 2026 12:00:00 AM GMT', ten - 10 * hour);
        same('13 Sep 275760 00:00:00 GMT', 8.64e15);
        // What a Date prints reads back as the same time, also before the year 0.
        for (const text of ['2026-01-01T10:00:00Z', '-000001-01-01T00:00:00Z', '-271821-04-20T00:00:00Z']) {
            const date = new Date(text);
            same(date.toUTCString(), date.getTime());
            same(date.toString(), date.getTime());
        }
        'passed'
    "#;
    for tier in [Tier::Interp, Tier::Bytecode, Tier::Jit] {
        let mut engine = Engine::new();
        engine.set_tier(tier);
        engine.set_tier_threshold(0);
        match engine.eval(source, false).unwrap() {
            Completion::Value(value) => assert_eq!(value, "passed", "{tier:?}"),
            Completion::Throw { name, message } => panic!("{tier:?}: {name}: {message}"),
        }
    }
}

#[test]
fn dates_that_node_reads_beyond_mail_dates() {
    let source = r#"
        function same(text, expected) {
            for (const actual of [Date.parse(text), new Date(text).getTime()]) {
                if (!Object.is(actual, expected)) throw new Error(`${text}: got ${actual}, expected ${expected}`);
            }
        }
        const hour = 3600000;
        const day = Date.UTC(2026, 0, 1);
        const ten = day + 10 * hour;
        // The obsolete form of HTTP dates (RFC 9110, 5.6.7), and other dates with hyphens.
        same('Sunday, 06-Nov-94 08:49:37 GMT', 784111777000);
        same('01-Jan-2026 10:00 -0500', ten + 5 * hour);
        same('Jan-01-2026 10:00 GMT', ten);
        same('01-31-2026', day + 30 * 24 * hour);
        // Numbers alone are month, day and year, or year, month and day.
        same('1/31/2026 10:00 GMT', 1769853600000);
        same('1/31/26', day + 30 * 24 * hour);
        same('2026/1/31 10:00 PM', ten + (30 * 24 + 12) * hour);
        // A zone can touch the time, half of the day or year that is before it.
        same('01 Jan 2026 10:00:00Z', ten);
        same('01 Jan 2026 10:00:00+0000', ten);
        same('01 Jan 2026 10:00-05:30', ten + 5.5 * hour);
        same('01 Jan 2026 10:00 AM+0000', ten);
        same('01 Jan 2026 10:00 PM-5', ten + 17 * hour);
        same('01 Jan 2026GMT', day);
        same('01 Jan 2026 10:00:00 Jan-PST', ten + 8 * hour);
        // One number after the year says nothing.
        same('Jan-05 2026 10', day + 4 * 24 * hour);
        same('Jan-05 2026 10 GMT', day + 4 * 24 * hour);
        same('01 Jan 2026 5 10:00', ten);
        same('01 Jan 2026 10:00:00.000 GMT', ten);
        same('01 Jan 2026 10:00:00.5', ten + 500);
        same('01 Jan 2026 10:00:00.1239+0200', ten - 2 * hour + 123);
        same('01 Jan 2026 24:00:00.000', day + 24 * hour);
        for (const text of [
            '13/1/2026', '1/32/2026', '2026/31/1', '1/31', '1/2/3/4', '01 Jan', '01 Jan 2026 5 6 10:00',
            // Node takes the first two numbers of this one for the date, the 1st as its year.
            '5 01 Jan 2026 10:00',
            '01 Jan 2026 10:00:00GMT', '01 Jan 2026 10:00PM', '01 Jan 2026 10:00 AMGMT', '01 Jan 2026 13:00 PM',
            '01 Jan 2026 10:00:00.', '01 Jan 2026 10:00:00.12x', '01 Jan 2026 10:00.5', '01 Jan 2026 24:00:00.001',
            '01 Jan 2026+0200', 'Jan 1st 2026',
        ]) same(text, NaN);
        'passed'
    "#;
    for tier in [Tier::Interp, Tier::Bytecode, Tier::Jit] {
        let mut engine = Engine::new();
        engine.set_tier(tier);
        engine.set_tier_threshold(0);
        match engine.eval(source, false).unwrap() {
            Completion::Value(value) => assert_eq!(value, "passed", "{tier:?}"),
            Completion::Throw { name, message } => panic!("{tier:?}: {name}: {message}"),
        }
    }
}

// Copyright (c) 2023, Yuri6037
//
// All rights reserved.
//
// Redistribution and use in source and binary forms, with or without modification,
// are permitted provided that the following conditions are met:
//
// * Redistributions of source code must retain the above copyright notice,
// this list of conditions and the following disclaimer.
// * Redistributions in binary form must reproduce the above copyright notice,
// this list of conditions and the following disclaimer in the documentation
// and/or other materials provided with the distribution.
// * Neither the name of time-tz nor the names of its contributors
// may be used to endorse or promote products derived from this software
// without specific prior written permission.
//
// THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS
// "AS IS" AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT
// LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR
// A PARTICULAR PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT OWNER OR
// CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL, SPECIAL,
// EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT LIMITED TO,
// PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE, DATA, OR
// PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY THEORY OF
// LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT (INCLUDING
// NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE OF THIS
// SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.

//! This provides traits and utilities to work with timezones to time-rs and additionally has an
//! implementation of IANA timezone database. To disable the integrated IANA/windows databases,
//! one can simply remove the `db` default feature.

// See https://doc.rust-lang.org/beta/unstable-book/language-features/doc-cfg.html & https://github.com/rust-lang/rust/pull/89596
#![cfg_attr(docsrs, feature(doc_auto_cfg))]

mod ext;
pub mod zoned;

mod binary_search;
mod interface;
mod timezone_impl;

#[cfg(feature = "db")]
pub mod timezones;

pub use ext::*;
pub use interface::*;

#[cfg(feature = "system")]
pub mod system;

#[cfg(feature = "posix-tz")]
pub mod posix_tz;

#[cfg(feature = "db_impl")]
pub use timezone_impl::Tz;

#[cfg(test)]
mod tests {
    use crate::Offset;
    use crate::OffsetDateTimeExt;
    use crate::PrimitiveDateTimeExt;
    use crate::TimeZone;
    use crate::timezones;
    use crate::zoned::Duration;
    use crate::{OffsetResultExt, ToTimezone};
    use time::OffsetDateTime;
    use time::macros::{datetime, offset};

    #[test]
    fn names() {
        //This test verifies that windows timezone names work fine.
        let shanghai = timezones::get_by_name("Asia/Shanghai");
        let china = timezones::get_by_name("China Standard Time");
        assert!(shanghai.is_some());
        assert!(china.is_some());
        assert_eq!(shanghai, china);
    }

    #[test]
    fn find() {
        let zones_iana = timezones::find_by_name("Asia");
        //let zones_win = timezones::find_by_name("China Standard Time");
        assert!(zones_iana.len() > 1);
        //assert!(zones_win.len() > 1);
    }

    #[test]
    fn offsets_and_name() {
        let tz = timezones::db::europe::LONDON;
        assert_eq!(tz.name(), "Europe/London");
        let offset = tz.get_offset_utc(&OffsetDateTime::now_utc());
        assert!(!offset.name().is_empty());
    }

    #[test]
    fn london_to_berlin() {
        let dt = datetime!(2016-10-8 17:0:0).assume_timezone_utc(timezones::db::europe::LONDON);
        let converted = dt.to_timezone(timezones::db::europe::BERLIN);
        let expected =
            datetime!(2016-10-8 18:0:0).assume_timezone_utc(timezones::db::europe::BERLIN);
        assert_eq!(converted, expected);
    }

    #[test]
    fn london_to_berlin_name() {
        let dt = datetime!(2016-10-8 17:0:0).assume_timezone_utc(timezones::db::europe::LONDON);
        let converted = dt.to_timezone("Europe/Berlin").unwrap();
        let expected =
            datetime!(2016-10-8 18:0:0).assume_timezone_utc(timezones::db::europe::BERLIN);
        assert_eq!(converted, expected);
    }

    #[test]
    fn dst() {
        let london = timezones::db::europe::LONDON;
        let odt1 = datetime!(2021-01-01 12:0:0 UTC);
        assert_eq!(odt1.to_timezone(london), datetime!(2021-01-01 12:0:0 +0));
        let odt2 = datetime!(2021-07-01 12:0:0 UTC);
        // Adding offset to datetime call causes VERY surprising result: hours randomly changes!!
        // When using UTC followed by .to_offset no surprising result.
        assert_eq!(
            odt2.to_timezone(london),
            datetime!(2021-07-01 12:0:0 UTC).to_offset(offset!(+1))
        );
    }

    #[test]
    fn handles_forward_changeover() {
        assert_eq!(
            datetime!(2022-03-27 01:30)
                .assume_timezone(timezones::db::CET)
                .unwrap(),
            datetime!(2022-03-27 01:30 +01:00)
        );
    }

    #[test]
    fn handles_after_changeover() {
        assert_eq!(
            datetime!(2022-03-27 03:30)
                .assume_timezone(timezones::db::CET)
                .unwrap(),
            datetime!(2022-03-27 03:30 +02:00)
        );
    }

    #[test]
    fn handles_broken_time() {
        assert!(
            datetime!(2022-03-27 02:30)
                .assume_timezone(timezones::db::CET)
                .is_undefined()
        );
    }

    #[test]
    fn handles_backward_changeover() {
        // During backward changeover, the hour between 02:00 and 03:00 occurs twice, so either answer is correct
        assert_eq!(
            datetime!(2022-10-30 02:30)
                .assume_timezone(timezones::db::CET)
                .unwrap_or_else(|e| e.unwrap_first()),
            datetime!(2022-10-30 02:30 +02:00)
        );
        assert_eq!(
            datetime!(2022-10-30 02:30)
                .assume_timezone(timezones::db::CET)
                .unwrap_or_else(|e| e.unwrap_second()),
            datetime!(2022-10-30 02:30 +01:00)
        );
    }

    #[test]
    fn handles_replace_time_in_timezone_from_primitive() {
        assert_eq!(
            datetime!(2023-03-26 0:00)
                .assume_timezone(timezones::db::europe::STOCKHOLM)
                .unwrap(),
            datetime!(2023-03-25 23:00 UTC)
        );
    }

    #[test]
    fn handles_replace_time_in_timezone() {
        assert_eq!(
            datetime!(2023-03-26 6:00 UTC)
                .with_timezone(timezones::db::europe::STOCKHOLM)
                .replace_time(time::Time::MIDNIGHT)
                .unwrap()
                .offset_date_time(),
            datetime!(2023-03-25 23:00 UTC)
        );
    }

    #[test]
    fn zoned_date_time_add_duration() {
        assert_eq!(
            (datetime!(2023-01-01 22:00)
                .with_timezone(timezones::db::europe::STOCKHOLM)
                .unwrap()
                + Duration::days(1))
            .offset_date_time(),
            datetime!(2023-01-02 22:00)
                .with_timezone(timezones::db::europe::STOCKHOLM)
                .unwrap()
                .offset_date_time()
        );
        assert_eq!(
            (datetime!(2023-03-25 22:00)
                .with_timezone(timezones::db::europe::STOCKHOLM)
                .unwrap()
                + Duration::days(1))
            .offset_date_time(),
            datetime!(2023-03-26 22:00)
                .with_timezone(timezones::db::europe::STOCKHOLM)
                .unwrap()
                .offset_date_time()
        );
        assert_eq!(
            (datetime!(2023-03-25 22:00)
                .with_timezone(timezones::db::europe::STOCKHOLM)
                .unwrap()
                + Duration::hours(24))
            .offset_date_time(),
            datetime!(2023-03-26 23:00)
                .with_timezone(timezones::db::europe::STOCKHOLM)
                .unwrap()
                .offset_date_time()
        );
        assert_eq!(
            (datetime!(2023-03-26 1:00)
                .with_timezone(timezones::db::europe::STOCKHOLM)
                .unwrap()
                + Duration::hours(1))
            .offset_date_time(),
            datetime!(2023-03-26 3:00)
                .with_timezone(timezones::db::europe::STOCKHOLM)
                .unwrap()
                .offset_date_time()
        );
    }

    #[test]
    fn errors() {
        let datetime =
            datetime!(2024-03-31 02:30:00).assume_timezone(timezones::db::europe::BUDAPEST);
        assert!(datetime.is_undefined());
        let datetime =
            datetime!(2024-03-31 02:29:00).assume_timezone(timezones::db::europe::BUDAPEST);
        assert!(datetime.is_undefined());
    }

    #[test]
    fn canada_2026_year_round_time() {
        // tz 2026e: these zones stay on UTC-7, UTC-6 and UTC-5 after 2026-11-01.
        let dt = datetime!(2026-12-15 12:00 UTC);
        let zones = [
            (timezones::db::america::VANCOUVER, offset!(-7)),
            (timezones::db::america::EDMONTON, offset!(-6)),
            (timezones::db::america::INUVIK, offset!(-6)),
            (timezones::db::america::WINNIPEG, offset!(-5)),
        ];
        for (tz, expected) in zones {
            assert_eq!(dt.to_timezone(tz).offset(), expected, "{}", tz.name());
        }
    }

    #[test]
    fn canada_windows_names() {
        // Windows zone names added in 2026 (CLDR windowsZones.xml).
        let names = [
            ("British Columbia Standard Time", "America/Vancouver"),
            ("Alberta Standard Time", "America/Edmonton"),
            ("Manitoba Standard Time", "America/Winnipeg"),
        ];
        for (win, iana) in names {
            let tz = timezones::get_by_name(win);
            assert!(tz.is_some(), "{win}");
            assert_eq!(tz, timezones::get_by_name(iana));
        }
    }

    #[test]
    fn zone_line() {
        let dt = datetime!(2004-10-31 1:59:59).assume_timezone(timezones::db::asia::ALMATY);
        assert!(!dt.is_ambiguous());
        assert_eq!(dt.unwrap().unix_timestamp(), 1099162799);
        let off = OffsetDateTime::from_unix_timestamp(-1830380400)
            .unwrap()
            .to_timezone(timezones::db::africa::BISSAU)
            .offset();
        let (h, m, s) = off.as_hms();
        let offs = (h as isize * 3600) + (m as isize * 60) + (s as isize);
        assert_eq!(offs, -3600);
    }

    #[test]
    #[cfg(feature = "posix-tz")]
    fn after2100() {
        let off = OffsetDateTime::from_unix_timestamp(4118083200)
            .unwrap()
            .to_timezone(timezones::db::america::NEW_YORK)
            .offset();
        let (h, m, s) = off.as_hms();
        let offs = (h as isize * 3600) + (m as isize * 60) + (s as isize);
        assert_eq!(offs, -14400);
        let off = OffsetDateTime::from_unix_timestamp(4141760400)
            .unwrap()
            .to_timezone(timezones::db::australia::SYDNEY)
            .offset();
        let (h, m, s) = off.as_hms();
        let offs = (h as isize * 3600) + (m as isize * 60) + (s as isize);
        assert_eq!(offs, 39600);
        let off = OffsetDateTime::from_unix_timestamp(4102444800)
            .unwrap()
            .to_timezone(timezones::db::australia::SYDNEY)
            .offset();
        let (h, m, s) = off.as_hms();
        let offs = (h as isize * 3600) + (m as isize * 60) + (s as isize);
        assert_eq!(offs, 39600);
        let off = OffsetDateTime::from_unix_timestamp(4105123200)
            .unwrap()
            .to_timezone(timezones::db::australia::MELBOURNE)
            .offset();
        let (h, m, s) = off.as_hms();
        let offs = (h as isize * 3600) + (m as isize * 60) + (s as isize);
        assert_eq!(offs, 39600);
        let off = OffsetDateTime::from_unix_timestamp(4118083200)
            .unwrap()
            .to_timezone(timezones::db::australia::LORD_HOWE)
            .offset();
        let (h, m, s) = off.as_hms();
        let offs = (h as isize * 3600) + (m as isize * 60) + (s as isize);
        assert_eq!(offs, 37800);
        let off = OffsetDateTime::from_unix_timestamp(4133980800)
            .unwrap()
            .to_timezone(timezones::db::pacific::AUCKLAND)
            .offset();
        let (h, m, s) = off.as_hms();
        let offs = (h as isize * 3600) + (m as isize * 60) + (s as isize);
        assert_eq!(offs, 46800);
        let off = OffsetDateTime::from_unix_timestamp(5680281600)
            .unwrap()
            .to_timezone(timezones::db::america::SANTIAGO)
            .offset();
        let (h, m, s) = off.as_hms();
        let offs = (h as isize * 3600) + (m as isize * 60) + (s as isize);
        assert_eq!(offs, -10800);
        let off = OffsetDateTime::from_unix_timestamp(5695920000)
            .unwrap()
            .to_timezone(timezones::db::europe::LONDON)
            .offset();
        let (h, m, s) = off.as_hms();
        let offs = (h as isize * 3600) + (m as isize * 60) + (s as isize);
        assert_eq!(offs, 3600);
    }
}

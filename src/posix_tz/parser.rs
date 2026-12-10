// Copyright (c) 2022, Yuri6037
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

use nom::branch::alt;
use nom::bytes::complete::{is_not, take_while_m_n};
use nom::character::complete::{char as cchar, digit1};
use nom::combinator::{eof, map_res, opt};
use nom::sequence::{delimited, preceded, terminated};
use nom::{IResult, Parser};

const TZNAME_MAX: usize = 16;

type Result<'a, T> = IResult<&'a str, T>;

#[derive(Eq, PartialEq, Debug)]
pub struct Time {
    pub hh: u8,
    pub mm: Option<u8>,
    pub ss: Option<u8>,
}

#[derive(Eq, PartialEq, Debug)]
pub struct Offset {
    pub positive: bool,
    pub time: Time,
}

#[derive(Eq, PartialEq, Debug, Copy, Clone)]
pub enum Date {
    J(u16),
    N(u16),
    M { m: u8, n: u8, d: u8 },
}

#[derive(Eq, PartialEq, Debug)]
pub struct Rule {
    pub start: (Date, Option<Time>),
    pub end: (Date, Option<Time>),
}

#[derive(Eq, PartialEq, Debug)]
pub struct Std<'a> {
    pub name: &'a str,
    pub offset: Offset,
}

#[derive(Eq, PartialEq, Debug)]
pub struct Dst<'a> {
    pub name: &'a str,
    pub offset: Option<Offset>,
    pub rule: Option<Rule>,
}

#[derive(Eq, PartialEq, Debug)]
pub enum Tz<'a> {
    Short(&'a str),
    Expanded { std: Std<'a>, dst: Option<Dst<'a>> },
}

fn quoted_name(input: &str) -> Result<'_, &str> {
    delimited(cchar('<'), is_not("<>"), cchar('>')).parse(input)
}

fn unquoted_name(input: &str) -> Result<'_, &str> {
    take_while_m_n(3, TZNAME_MAX, |c: char| c.is_alphabetic())(input)
}

fn name(input: &str) -> Result<'_, &str> {
    alt((quoted_name, unquoted_name)).parse(input)
}

fn time_component(input: &str) -> Result<'_, u8> {
    map_res(digit1, |v: &str| v.parse::<u8>()).parse(input)
}

fn time_component_opt(input: &str) -> Result<'_, u8> {
    let (v, v1) = preceded(cchar(':'), time_component).parse(input)?;
    Ok((v, v1))
}

fn sign(input: &str) -> Result<'_, char> {
    alt((cchar('+'), cchar('-'))).parse(input)
}

fn time(input: &str) -> Result<'_, Time> {
    (
        time_component,
        opt(time_component_opt),
        opt(time_component_opt),
    )
        .parse(input)
        .map(|(input, (hh, mm, ss))| (input, Time { hh, mm, ss }))
}

fn time_opt(input: &str) -> Result<'_, Time> {
    preceded(
        cchar('/'),
        (
            time_component,
            opt(time_component_opt),
            opt(time_component_opt),
        ),
    )
    .parse(input)
    .map(|(input, (hh, mm, ss))| (input, Time { hh, mm, ss }))
}

fn offset(input: &str) -> Result<'_, Offset> {
    let (input, (sign, time)) = (opt(sign), time).parse(input)?;
    let positive = sign.map(|v| v == '+').unwrap_or(true);
    Ok((input, Offset { positive, time }))
}

fn date_j(input: &str) -> Result<'_, Date> {
    preceded(cchar('J'), map_res(digit1, |v: &str| v.parse::<u16>()))
        .parse(input)
        .map(|(input, n)| (input, Date::J(n)))
}

fn date_n(input: &str) -> Result<'_, Date> {
    map_res(digit1, |v: &str| v.parse::<u16>())
        .parse(input)
        .map(|(input, n)| (input, Date::N(n)))
}

fn date_m(input: &str) -> Result<'_, Date> {
    (
        preceded(cchar('M'), map_res(digit1, |v: &str| v.parse::<u8>())),
        preceded(cchar('.'), map_res(digit1, |v: &str| v.parse::<u8>())),
        preceded(cchar('.'), map_res(digit1, |v: &str| v.parse::<u8>())),
    )
        .parse(input)
        .map(|(input, (m, n, d))| (input, Date::M { m, n, d }))
}

fn date(input: &str) -> Result<'_, Date> {
    alt((date_j, date_m, date_n)).parse(input)
}

fn rule(input: &str) -> Result<'_, Rule> {
    (
        preceded(cchar(','), (date, opt(time_opt))),
        preceded(cchar(','), (date, opt(time_opt))),
    )
        .parse(input)
        .map(|(input, (start, end))| (input, Rule { start, end }))
}

fn std(input: &str) -> Result<'_, Std<'_>> {
    (name, offset)
        .parse(input)
        .map(|(input, (name, offset))| (input, Std { name, offset }))
}

fn dst(input: &str) -> Result<'_, Dst<'_>> {
    (name, opt(offset), opt(rule))
        .parse(input)
        .map(|(input, (name, offset, rule))| (input, Dst { name, offset, rule }))
}

fn tz_short(input: &str) -> Result<'_, Tz<'_>> {
    preceded(cchar(':'), name)
        .parse(input)
        .map(|(input, name)| (input, Tz::Short(name)))
}

fn tz_expanded(input: &str) -> Result<'_, Tz<'_>> {
    (std, opt(dst))
        .parse(input)
        .map(|(input, (std, dst))| (input, Tz::Expanded { std, dst }))
}

pub fn entry(input: &str) -> Result<'_, Tz<'_>> {
    terminated(alt((tz_short, tz_expanded)), eof).parse(input)
}

#[cfg(test)]
mod tests {
    use crate::posix_tz::parser::{Date, Dst, Offset, Rule, Std, Time, Tz, entry};

    #[test]
    fn basic() {
        let str = "ABC+1:00DEF,M1.2.3/4,56";
        let (_, test) = entry(str).unwrap();
        assert_eq!(
            test,
            Tz::Expanded {
                std: Std {
                    name: "ABC",
                    offset: Offset {
                        positive: true,
                        time: Time {
                            hh: 1,
                            mm: Some(0),
                            ss: None,
                        },
                    },
                },
                dst: Some(Dst {
                    name: "DEF",
                    offset: None,
                    rule: Some(Rule {
                        start: (
                            Date::M { m: 1, n: 2, d: 3 },
                            Some(Time {
                                hh: 4,
                                mm: None,
                                ss: None,
                            })
                        ),
                        end: (Date::N(56), None),
                    }),
                }),
            }
        )
    }
}

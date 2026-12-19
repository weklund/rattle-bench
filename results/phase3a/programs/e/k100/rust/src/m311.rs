pub fn mix_311(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(328);
    acc = helper_311_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 6287);
    acc = helper_311_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 6288);
    acc = helper_311_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 6289);
    acc = helper_311_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 6290);
    acc = helper_311_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 6291);
    acc = helper_311_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 6292);
    acc = helper_311_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 6293);
    acc = helper_311_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 6294);
    acc = helper_311_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 6295);
    acc = helper_311_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 6296);
    acc = helper_311_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 6297);
    acc = helper_311_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 6298);
    acc = helper_311_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 6299);
    acc = helper_311_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 6300);
    acc = helper_311_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 6301);
    acc = helper_311_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 6302);
    acc = helper_311_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 6303);
    acc = helper_311_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 6304);
    acc = helper_311_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 6305);
    acc = helper_311_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 6306);
    acc = helper_311_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 6307);
    acc = helper_311_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 6308);
    acc = helper_311_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 6309);
    acc = helper_311_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 6310);
    acc = helper_311_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 6311);
    acc = helper_311_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 6312);
    acc = helper_311_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 6313);
    acc = helper_311_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 6314);
    acc = helper_311_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 6315);
    acc = helper_311_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 6316);
    acc = helper_311_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 6317);
    acc = helper_311_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 6318);
    acc = helper_311_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 6319);
    acc = helper_311_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 6320);
    acc = helper_311_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 6321);
    acc = helper_311_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 6322);
    acc
}

pub fn helper_311_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(311);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 9641)
}

pub fn helper_311_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(312);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 9642)
}

pub fn helper_311_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(313);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 9643)
}

pub fn helper_311_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(314);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 9644)
}

pub fn helper_311_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(315);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 9645)
}

pub fn helper_311_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(316);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 9646)
}

pub fn helper_311_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(317);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 9647)
}

pub fn helper_311_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(318);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 9648)
}

pub fn helper_311_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(319);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 9649)
}

pub fn helper_311_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(320);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 9650)
}

pub fn helper_311_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(321);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 9651)
}

pub fn helper_311_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(322);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 9652)
}

pub fn helper_311_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(323);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 9653)
}

pub fn helper_311_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(324);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 9654)
}

pub fn helper_311_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(325);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 9655)
}

pub fn helper_311_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(326);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 9656)
}

pub fn helper_311_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(327);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 9657)
}

pub fn helper_311_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(328);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 9658)
}

pub fn helper_311_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(329);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 9659)
}

pub fn helper_311_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(330);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 9660)
}

pub fn helper_311_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(331);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 9661)
}

pub fn helper_311_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(332);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 9662)
}

pub fn helper_311_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(333);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 9663)
}

pub fn helper_311_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(334);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 9664)
}

pub fn helper_311_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(335);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 9665)
}

pub fn helper_311_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(336);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 9666)
}

pub fn helper_311_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(337);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 9667)
}

pub fn helper_311_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(338);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 9668)
}

pub fn helper_311_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(339);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 9669)
}

pub fn helper_311_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(340);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 9670)
}

pub fn helper_311_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(341);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 9671)
}

pub fn helper_311_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(342);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 9672)
}

pub fn helper_311_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(343);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 9673)
}

pub fn helper_311_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(344);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 9674)
}

pub fn helper_311_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(345);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 9675)
}

pub fn helper_311_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(346);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 9676)
}

pub fn mix_385(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(402);
    acc = helper_385_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 7545);
    acc = helper_385_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 7546);
    acc = helper_385_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 7547);
    acc = helper_385_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 7548);
    acc = helper_385_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 7549);
    acc = helper_385_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 7550);
    acc = helper_385_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 7551);
    acc = helper_385_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 7552);
    acc = helper_385_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 7553);
    acc = helper_385_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 7554);
    acc = helper_385_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 7555);
    acc = helper_385_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 7556);
    acc = helper_385_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 7557);
    acc = helper_385_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 7558);
    acc = helper_385_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 7559);
    acc = helper_385_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 7560);
    acc = helper_385_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 7561);
    acc = helper_385_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 7562);
    acc = helper_385_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 7563);
    acc = helper_385_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 7564);
    acc = helper_385_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 7565);
    acc = helper_385_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 7566);
    acc = helper_385_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 7567);
    acc = helper_385_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 7568);
    acc = helper_385_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 7569);
    acc = helper_385_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 7570);
    acc = helper_385_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 7571);
    acc = helper_385_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 7572);
    acc = helper_385_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 7573);
    acc = helper_385_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 7574);
    acc = helper_385_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 7575);
    acc = helper_385_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 7576);
    acc = helper_385_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 7577);
    acc = helper_385_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 7578);
    acc = helper_385_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 7579);
    acc = helper_385_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 7580);
    acc
}

pub fn helper_385_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(385);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 11935)
}

pub fn helper_385_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(386);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 11936)
}

pub fn helper_385_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(387);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 11937)
}

pub fn helper_385_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(388);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 11938)
}

pub fn helper_385_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(389);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 11939)
}

pub fn helper_385_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(390);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 11940)
}

pub fn helper_385_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(391);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 11941)
}

pub fn helper_385_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(392);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 11942)
}

pub fn helper_385_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(393);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 11943)
}

pub fn helper_385_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(394);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 11944)
}

pub fn helper_385_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(395);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 11945)
}

pub fn helper_385_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(396);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 11946)
}

pub fn helper_385_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(397);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 11947)
}

pub fn helper_385_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(398);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 11948)
}

pub fn helper_385_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(399);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 11949)
}

pub fn helper_385_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(400);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 11950)
}

pub fn helper_385_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(401);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 11951)
}

pub fn helper_385_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(402);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 11952)
}

pub fn helper_385_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(403);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 11953)
}

pub fn helper_385_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(404);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 11954)
}

pub fn helper_385_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(405);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 11955)
}

pub fn helper_385_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(406);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 11956)
}

pub fn helper_385_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(407);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 11957)
}

pub fn helper_385_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(408);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 11958)
}

pub fn helper_385_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(409);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 11959)
}

pub fn helper_385_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(410);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 11960)
}

pub fn helper_385_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(411);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 11961)
}

pub fn helper_385_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(412);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 11962)
}

pub fn helper_385_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(413);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 11963)
}

pub fn helper_385_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(414);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 11964)
}

pub fn helper_385_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(415);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 11965)
}

pub fn helper_385_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(416);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 11966)
}

pub fn helper_385_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(417);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 11967)
}

pub fn helper_385_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(418);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 11968)
}

pub fn helper_385_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(419);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 11969)
}

pub fn helper_385_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(420);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 11970)
}

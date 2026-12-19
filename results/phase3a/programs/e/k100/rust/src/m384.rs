pub fn mix_384(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(401);
    acc = helper_384_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 7528);
    acc = helper_384_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 7529);
    acc = helper_384_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 7530);
    acc = helper_384_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 7531);
    acc = helper_384_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 7532);
    acc = helper_384_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 7533);
    acc = helper_384_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 7534);
    acc = helper_384_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 7535);
    acc = helper_384_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 7536);
    acc = helper_384_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 7537);
    acc = helper_384_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 7538);
    acc = helper_384_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 7539);
    acc = helper_384_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 7540);
    acc = helper_384_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 7541);
    acc = helper_384_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 7542);
    acc = helper_384_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 7543);
    acc = helper_384_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 7544);
    acc = helper_384_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 7545);
    acc = helper_384_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 7546);
    acc = helper_384_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 7547);
    acc = helper_384_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 7548);
    acc = helper_384_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 7549);
    acc = helper_384_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 7550);
    acc = helper_384_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 7551);
    acc = helper_384_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 7552);
    acc = helper_384_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 7553);
    acc = helper_384_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 7554);
    acc = helper_384_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 7555);
    acc = helper_384_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 7556);
    acc = helper_384_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 7557);
    acc = helper_384_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 7558);
    acc = helper_384_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 7559);
    acc = helper_384_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 7560);
    acc = helper_384_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 7561);
    acc = helper_384_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 7562);
    acc = helper_384_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 7563);
    acc
}

pub fn helper_384_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(384);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 11904)
}

pub fn helper_384_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(385);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 11905)
}

pub fn helper_384_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(386);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 11906)
}

pub fn helper_384_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(387);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 11907)
}

pub fn helper_384_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(388);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 11908)
}

pub fn helper_384_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(389);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 11909)
}

pub fn helper_384_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(390);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 11910)
}

pub fn helper_384_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(391);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 11911)
}

pub fn helper_384_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(392);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 11912)
}

pub fn helper_384_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(393);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 11913)
}

pub fn helper_384_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(394);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 11914)
}

pub fn helper_384_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(395);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 11915)
}

pub fn helper_384_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(396);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 11916)
}

pub fn helper_384_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(397);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 11917)
}

pub fn helper_384_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(398);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 11918)
}

pub fn helper_384_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(399);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 11919)
}

pub fn helper_384_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(400);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 11920)
}

pub fn helper_384_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(401);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 11921)
}

pub fn helper_384_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(402);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 11922)
}

pub fn helper_384_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(403);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 11923)
}

pub fn helper_384_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(404);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 11924)
}

pub fn helper_384_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(405);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 11925)
}

pub fn helper_384_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(406);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 11926)
}

pub fn helper_384_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(407);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 11927)
}

pub fn helper_384_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(408);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 11928)
}

pub fn helper_384_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(409);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 11929)
}

pub fn helper_384_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(410);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 11930)
}

pub fn helper_384_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(411);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 11931)
}

pub fn helper_384_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(412);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 11932)
}

pub fn helper_384_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(413);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 11933)
}

pub fn helper_384_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(414);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 11934)
}

pub fn helper_384_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(415);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 11935)
}

pub fn helper_384_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(416);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 11936)
}

pub fn helper_384_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(417);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 11937)
}

pub fn helper_384_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(418);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 11938)
}

pub fn helper_384_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(419);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 11939)
}

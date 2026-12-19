pub fn mix_375(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(392);
    acc = helper_375_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 7375);
    acc = helper_375_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 7376);
    acc = helper_375_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 7377);
    acc = helper_375_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 7378);
    acc = helper_375_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 7379);
    acc = helper_375_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 7380);
    acc = helper_375_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 7381);
    acc = helper_375_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 7382);
    acc = helper_375_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 7383);
    acc = helper_375_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 7384);
    acc = helper_375_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 7385);
    acc = helper_375_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 7386);
    acc = helper_375_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 7387);
    acc = helper_375_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 7388);
    acc = helper_375_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 7389);
    acc = helper_375_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 7390);
    acc = helper_375_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 7391);
    acc = helper_375_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 7392);
    acc = helper_375_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 7393);
    acc = helper_375_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 7394);
    acc = helper_375_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 7395);
    acc = helper_375_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 7396);
    acc = helper_375_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 7397);
    acc = helper_375_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 7398);
    acc = helper_375_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 7399);
    acc = helper_375_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 7400);
    acc = helper_375_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 7401);
    acc = helper_375_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 7402);
    acc = helper_375_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 7403);
    acc = helper_375_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 7404);
    acc = helper_375_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 7405);
    acc = helper_375_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 7406);
    acc = helper_375_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 7407);
    acc = helper_375_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 7408);
    acc = helper_375_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 7409);
    acc = helper_375_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 7410);
    acc
}

pub fn helper_375_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(375);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 11625)
}

pub fn helper_375_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(376);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 11626)
}

pub fn helper_375_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(377);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 11627)
}

pub fn helper_375_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(378);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 11628)
}

pub fn helper_375_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(379);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 11629)
}

pub fn helper_375_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(380);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 11630)
}

pub fn helper_375_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(381);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 11631)
}

pub fn helper_375_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(382);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 11632)
}

pub fn helper_375_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(383);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 11633)
}

pub fn helper_375_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(384);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 11634)
}

pub fn helper_375_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(385);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 11635)
}

pub fn helper_375_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(386);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 11636)
}

pub fn helper_375_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(387);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 11637)
}

pub fn helper_375_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(388);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 11638)
}

pub fn helper_375_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(389);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 11639)
}

pub fn helper_375_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(390);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 11640)
}

pub fn helper_375_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(391);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 11641)
}

pub fn helper_375_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(392);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 11642)
}

pub fn helper_375_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(393);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 11643)
}

pub fn helper_375_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(394);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 11644)
}

pub fn helper_375_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(395);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 11645)
}

pub fn helper_375_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(396);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 11646)
}

pub fn helper_375_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(397);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 11647)
}

pub fn helper_375_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(398);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 11648)
}

pub fn helper_375_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(399);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 11649)
}

pub fn helper_375_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(400);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 11650)
}

pub fn helper_375_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(401);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 11651)
}

pub fn helper_375_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(402);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 11652)
}

pub fn helper_375_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(403);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 11653)
}

pub fn helper_375_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(404);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 11654)
}

pub fn helper_375_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(405);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 11655)
}

pub fn helper_375_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(406);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 11656)
}

pub fn helper_375_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(407);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 11657)
}

pub fn helper_375_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(408);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 11658)
}

pub fn helper_375_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(409);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 11659)
}

pub fn helper_375_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(410);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 11660)
}

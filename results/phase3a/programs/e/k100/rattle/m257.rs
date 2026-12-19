pub fn mix_257(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(274);
    acc = helper_257_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 5369);
    acc = helper_257_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 5370);
    acc = helper_257_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 5371);
    acc = helper_257_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 5372);
    acc = helper_257_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 5373);
    acc = helper_257_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 5374);
    acc = helper_257_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 5375);
    acc = helper_257_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 5376);
    acc = helper_257_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 5377);
    acc = helper_257_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 5378);
    acc = helper_257_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 5379);
    acc = helper_257_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 5380);
    acc = helper_257_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 5381);
    acc = helper_257_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 5382);
    acc = helper_257_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 5383);
    acc = helper_257_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 5384);
    acc = helper_257_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 5385);
    acc = helper_257_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 5386);
    acc = helper_257_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 5387);
    acc = helper_257_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 5388);
    acc = helper_257_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 5389);
    acc = helper_257_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 5390);
    acc = helper_257_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 5391);
    acc = helper_257_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 5392);
    acc = helper_257_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 5393);
    acc = helper_257_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 5394);
    acc = helper_257_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 5395);
    acc = helper_257_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 5396);
    acc = helper_257_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 5397);
    acc = helper_257_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 5398);
    acc = helper_257_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 5399);
    acc = helper_257_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 5400);
    acc = helper_257_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 5401);
    acc = helper_257_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 5402);
    acc = helper_257_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 5403);
    acc = helper_257_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 5404);
    acc
}

pub fn helper_257_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(257);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 7967)
}

pub fn helper_257_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(258);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 7968)
}

pub fn helper_257_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(259);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 7969)
}

pub fn helper_257_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(260);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 7970)
}

pub fn helper_257_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(261);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 7971)
}

pub fn helper_257_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(262);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 7972)
}

pub fn helper_257_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(263);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 7973)
}

pub fn helper_257_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(264);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 7974)
}

pub fn helper_257_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(265);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 7975)
}

pub fn helper_257_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(266);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 7976)
}

pub fn helper_257_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(267);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 7977)
}

pub fn helper_257_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(268);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 7978)
}

pub fn helper_257_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(269);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 7979)
}

pub fn helper_257_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(270);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 7980)
}

pub fn helper_257_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(271);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 7981)
}

pub fn helper_257_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(272);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 7982)
}

pub fn helper_257_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(273);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 7983)
}

pub fn helper_257_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(274);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 7984)
}

pub fn helper_257_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(275);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 7985)
}

pub fn helper_257_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(276);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 7986)
}

pub fn helper_257_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(277);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 7987)
}

pub fn helper_257_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(278);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 7988)
}

pub fn helper_257_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(279);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 7989)
}

pub fn helper_257_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(280);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 7990)
}

pub fn helper_257_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(281);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 7991)
}

pub fn helper_257_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(282);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 7992)
}

pub fn helper_257_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(283);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 7993)
}

pub fn helper_257_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(284);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 7994)
}

pub fn helper_257_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(285);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 7995)
}

pub fn helper_257_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(286);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 7996)
}

pub fn helper_257_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(287);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 7997)
}

pub fn helper_257_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(288);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 7998)
}

pub fn helper_257_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(289);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 7999)
}

pub fn helper_257_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(290);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 8000)
}

pub fn helper_257_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(291);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 8001)
}

pub fn helper_257_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(292);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 8002)
}

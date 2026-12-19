pub fn mix_371(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(388);
    acc = helper_371_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 7307);
    acc = helper_371_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 7308);
    acc = helper_371_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 7309);
    acc = helper_371_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 7310);
    acc = helper_371_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 7311);
    acc = helper_371_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 7312);
    acc = helper_371_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 7313);
    acc = helper_371_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 7314);
    acc = helper_371_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 7315);
    acc = helper_371_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 7316);
    acc = helper_371_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 7317);
    acc = helper_371_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 7318);
    acc = helper_371_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 7319);
    acc = helper_371_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 7320);
    acc = helper_371_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 7321);
    acc = helper_371_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 7322);
    acc = helper_371_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 7323);
    acc = helper_371_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 7324);
    acc = helper_371_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 7325);
    acc = helper_371_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 7326);
    acc = helper_371_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 7327);
    acc = helper_371_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 7328);
    acc = helper_371_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 7329);
    acc = helper_371_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 7330);
    acc = helper_371_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 7331);
    acc = helper_371_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 7332);
    acc = helper_371_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 7333);
    acc = helper_371_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 7334);
    acc = helper_371_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 7335);
    acc = helper_371_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 7336);
    acc = helper_371_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 7337);
    acc = helper_371_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 7338);
    acc = helper_371_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 7339);
    acc = helper_371_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 7340);
    acc = helper_371_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 7341);
    acc = helper_371_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 7342);
    acc
}

pub fn helper_371_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(371);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 11501)
}

pub fn helper_371_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(372);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 11502)
}

pub fn helper_371_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(373);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 11503)
}

pub fn helper_371_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(374);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 11504)
}

pub fn helper_371_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(375);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 11505)
}

pub fn helper_371_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(376);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 11506)
}

pub fn helper_371_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(377);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 11507)
}

pub fn helper_371_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(378);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 11508)
}

pub fn helper_371_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(379);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 11509)
}

pub fn helper_371_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(380);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 11510)
}

pub fn helper_371_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(381);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 11511)
}

pub fn helper_371_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(382);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 11512)
}

pub fn helper_371_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(383);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 11513)
}

pub fn helper_371_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(384);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 11514)
}

pub fn helper_371_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(385);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 11515)
}

pub fn helper_371_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(386);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 11516)
}

pub fn helper_371_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(387);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 11517)
}

pub fn helper_371_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(388);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 11518)
}

pub fn helper_371_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(389);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 11519)
}

pub fn helper_371_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(390);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 11520)
}

pub fn helper_371_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(391);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 11521)
}

pub fn helper_371_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(392);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 11522)
}

pub fn helper_371_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(393);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 11523)
}

pub fn helper_371_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(394);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 11524)
}

pub fn helper_371_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(395);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 11525)
}

pub fn helper_371_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(396);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 11526)
}

pub fn helper_371_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(397);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 11527)
}

pub fn helper_371_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(398);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 11528)
}

pub fn helper_371_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(399);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 11529)
}

pub fn helper_371_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(400);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 11530)
}

pub fn helper_371_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(401);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 11531)
}

pub fn helper_371_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(402);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 11532)
}

pub fn helper_371_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(403);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 11533)
}

pub fn helper_371_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(404);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 11534)
}

pub fn helper_371_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(405);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 11535)
}

pub fn helper_371_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(406);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 11536)
}

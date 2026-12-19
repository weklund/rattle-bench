pub fn mix_352(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(369);
    acc = helper_352_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 6984);
    acc = helper_352_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 6985);
    acc = helper_352_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 6986);
    acc = helper_352_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 6987);
    acc = helper_352_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 6988);
    acc = helper_352_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 6989);
    acc = helper_352_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 6990);
    acc = helper_352_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 6991);
    acc = helper_352_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 6992);
    acc = helper_352_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 6993);
    acc = helper_352_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 6994);
    acc = helper_352_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 6995);
    acc = helper_352_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 6996);
    acc = helper_352_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 6997);
    acc = helper_352_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 6998);
    acc = helper_352_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 6999);
    acc = helper_352_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 7000);
    acc = helper_352_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 7001);
    acc = helper_352_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 7002);
    acc = helper_352_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 7003);
    acc = helper_352_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 7004);
    acc = helper_352_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 7005);
    acc = helper_352_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 7006);
    acc = helper_352_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 7007);
    acc = helper_352_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 7008);
    acc = helper_352_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 7009);
    acc = helper_352_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 7010);
    acc = helper_352_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 7011);
    acc = helper_352_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 7012);
    acc = helper_352_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 7013);
    acc = helper_352_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 7014);
    acc = helper_352_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 7015);
    acc = helper_352_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 7016);
    acc = helper_352_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 7017);
    acc = helper_352_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 7018);
    acc = helper_352_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 7019);
    acc
}

pub fn helper_352_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(352);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 10912)
}

pub fn helper_352_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(353);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 10913)
}

pub fn helper_352_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(354);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 10914)
}

pub fn helper_352_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(355);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 10915)
}

pub fn helper_352_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(356);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 10916)
}

pub fn helper_352_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(357);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 10917)
}

pub fn helper_352_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(358);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 10918)
}

pub fn helper_352_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(359);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 10919)
}

pub fn helper_352_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(360);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 10920)
}

pub fn helper_352_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(361);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 10921)
}

pub fn helper_352_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(362);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 10922)
}

pub fn helper_352_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(363);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 10923)
}

pub fn helper_352_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(364);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 10924)
}

pub fn helper_352_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(365);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 10925)
}

pub fn helper_352_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(366);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 10926)
}

pub fn helper_352_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(367);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 10927)
}

pub fn helper_352_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(368);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 10928)
}

pub fn helper_352_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(369);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 10929)
}

pub fn helper_352_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(370);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 10930)
}

pub fn helper_352_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(371);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 10931)
}

pub fn helper_352_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(372);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 10932)
}

pub fn helper_352_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(373);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 10933)
}

pub fn helper_352_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(374);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 10934)
}

pub fn helper_352_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(375);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 10935)
}

pub fn helper_352_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(376);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 10936)
}

pub fn helper_352_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(377);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 10937)
}

pub fn helper_352_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(378);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 10938)
}

pub fn helper_352_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(379);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 10939)
}

pub fn helper_352_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(380);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 10940)
}

pub fn helper_352_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(381);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 10941)
}

pub fn helper_352_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(382);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 10942)
}

pub fn helper_352_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(383);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 10943)
}

pub fn helper_352_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(384);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 10944)
}

pub fn helper_352_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(385);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 10945)
}

pub fn helper_352_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(386);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 10946)
}

pub fn helper_352_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(387);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 10947)
}

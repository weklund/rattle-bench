pub fn mix_353(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(370);
    acc = helper_353_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 7001);
    acc = helper_353_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 7002);
    acc = helper_353_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 7003);
    acc = helper_353_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 7004);
    acc = helper_353_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 7005);
    acc = helper_353_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 7006);
    acc = helper_353_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 7007);
    acc = helper_353_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 7008);
    acc = helper_353_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 7009);
    acc = helper_353_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 7010);
    acc = helper_353_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 7011);
    acc = helper_353_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 7012);
    acc = helper_353_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 7013);
    acc = helper_353_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 7014);
    acc = helper_353_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 7015);
    acc = helper_353_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 7016);
    acc = helper_353_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 7017);
    acc = helper_353_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 7018);
    acc = helper_353_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 7019);
    acc = helper_353_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 7020);
    acc = helper_353_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 7021);
    acc = helper_353_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 7022);
    acc = helper_353_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 7023);
    acc = helper_353_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 7024);
    acc = helper_353_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 7025);
    acc = helper_353_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 7026);
    acc = helper_353_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 7027);
    acc = helper_353_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 7028);
    acc = helper_353_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 7029);
    acc = helper_353_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 7030);
    acc = helper_353_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 7031);
    acc = helper_353_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 7032);
    acc = helper_353_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 7033);
    acc = helper_353_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 7034);
    acc = helper_353_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 7035);
    acc = helper_353_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 7036);
    acc
}

pub fn helper_353_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(353);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 10943)
}

pub fn helper_353_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(354);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 10944)
}

pub fn helper_353_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(355);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 10945)
}

pub fn helper_353_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(356);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 10946)
}

pub fn helper_353_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(357);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 10947)
}

pub fn helper_353_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(358);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 10948)
}

pub fn helper_353_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(359);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 10949)
}

pub fn helper_353_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(360);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 10950)
}

pub fn helper_353_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(361);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 10951)
}

pub fn helper_353_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(362);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 10952)
}

pub fn helper_353_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(363);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 10953)
}

pub fn helper_353_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(364);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 10954)
}

pub fn helper_353_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(365);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 10955)
}

pub fn helper_353_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(366);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 10956)
}

pub fn helper_353_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(367);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 10957)
}

pub fn helper_353_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(368);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 10958)
}

pub fn helper_353_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(369);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 10959)
}

pub fn helper_353_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(370);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 10960)
}

pub fn helper_353_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(371);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 10961)
}

pub fn helper_353_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(372);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 10962)
}

pub fn helper_353_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(373);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 10963)
}

pub fn helper_353_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(374);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 10964)
}

pub fn helper_353_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(375);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 10965)
}

pub fn helper_353_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(376);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 10966)
}

pub fn helper_353_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(377);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 10967)
}

pub fn helper_353_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(378);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 10968)
}

pub fn helper_353_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(379);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 10969)
}

pub fn helper_353_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(380);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 10970)
}

pub fn helper_353_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(381);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 10971)
}

pub fn helper_353_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(382);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 10972)
}

pub fn helper_353_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(383);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 10973)
}

pub fn helper_353_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(384);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 10974)
}

pub fn helper_353_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(385);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 10975)
}

pub fn helper_353_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(386);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 10976)
}

pub fn helper_353_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(387);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 10977)
}

pub fn helper_353_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(388);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 10978)
}

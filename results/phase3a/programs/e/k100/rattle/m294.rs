pub fn mix_294(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(311);
    acc = helper_294_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 5998);
    acc = helper_294_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 5999);
    acc = helper_294_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 6000);
    acc = helper_294_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 6001);
    acc = helper_294_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 6002);
    acc = helper_294_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 6003);
    acc = helper_294_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 6004);
    acc = helper_294_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 6005);
    acc = helper_294_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 6006);
    acc = helper_294_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 6007);
    acc = helper_294_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 6008);
    acc = helper_294_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 6009);
    acc = helper_294_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 6010);
    acc = helper_294_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 6011);
    acc = helper_294_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 6012);
    acc = helper_294_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 6013);
    acc = helper_294_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 6014);
    acc = helper_294_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 6015);
    acc = helper_294_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 6016);
    acc = helper_294_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 6017);
    acc = helper_294_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 6018);
    acc = helper_294_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 6019);
    acc = helper_294_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 6020);
    acc = helper_294_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 6021);
    acc = helper_294_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 6022);
    acc = helper_294_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 6023);
    acc = helper_294_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 6024);
    acc = helper_294_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 6025);
    acc = helper_294_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 6026);
    acc = helper_294_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 6027);
    acc = helper_294_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 6028);
    acc = helper_294_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 6029);
    acc = helper_294_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 6030);
    acc = helper_294_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 6031);
    acc = helper_294_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 6032);
    acc = helper_294_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 6033);
    acc
}

pub fn helper_294_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(294);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 9114)
}

pub fn helper_294_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(295);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 9115)
}

pub fn helper_294_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(296);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 9116)
}

pub fn helper_294_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(297);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 9117)
}

pub fn helper_294_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(298);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 9118)
}

pub fn helper_294_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(299);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 9119)
}

pub fn helper_294_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(300);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 9120)
}

pub fn helper_294_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(301);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 9121)
}

pub fn helper_294_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(302);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 9122)
}

pub fn helper_294_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(303);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 9123)
}

pub fn helper_294_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(304);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 9124)
}

pub fn helper_294_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(305);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 9125)
}

pub fn helper_294_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(306);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 9126)
}

pub fn helper_294_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(307);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 9127)
}

pub fn helper_294_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(308);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 9128)
}

pub fn helper_294_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(309);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 9129)
}

pub fn helper_294_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(310);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 9130)
}

pub fn helper_294_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(311);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 9131)
}

pub fn helper_294_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(312);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 9132)
}

pub fn helper_294_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(313);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 9133)
}

pub fn helper_294_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(314);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 9134)
}

pub fn helper_294_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(315);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 9135)
}

pub fn helper_294_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(316);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 9136)
}

pub fn helper_294_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(317);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 9137)
}

pub fn helper_294_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(318);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 9138)
}

pub fn helper_294_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(319);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 9139)
}

pub fn helper_294_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(320);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 9140)
}

pub fn helper_294_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(321);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 9141)
}

pub fn helper_294_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(322);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 9142)
}

pub fn helper_294_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(323);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 9143)
}

pub fn helper_294_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(324);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 9144)
}

pub fn helper_294_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(325);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 9145)
}

pub fn helper_294_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(326);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 9146)
}

pub fn helper_294_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(327);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 9147)
}

pub fn helper_294_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(328);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 9148)
}

pub fn helper_294_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(329);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 9149)
}

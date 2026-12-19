pub fn mix_291(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(308);
    acc = helper_291_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 5947);
    acc = helper_291_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 5948);
    acc = helper_291_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 5949);
    acc = helper_291_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 5950);
    acc = helper_291_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 5951);
    acc = helper_291_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 5952);
    acc = helper_291_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 5953);
    acc = helper_291_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 5954);
    acc = helper_291_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 5955);
    acc = helper_291_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 5956);
    acc = helper_291_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 5957);
    acc = helper_291_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 5958);
    acc = helper_291_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 5959);
    acc = helper_291_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 5960);
    acc = helper_291_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 5961);
    acc = helper_291_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 5962);
    acc = helper_291_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 5963);
    acc = helper_291_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 5964);
    acc = helper_291_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 5965);
    acc = helper_291_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 5966);
    acc = helper_291_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 5967);
    acc = helper_291_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 5968);
    acc = helper_291_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 5969);
    acc = helper_291_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 5970);
    acc = helper_291_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 5971);
    acc = helper_291_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 5972);
    acc = helper_291_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 5973);
    acc = helper_291_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 5974);
    acc = helper_291_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 5975);
    acc = helper_291_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 5976);
    acc = helper_291_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 5977);
    acc = helper_291_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 5978);
    acc = helper_291_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 5979);
    acc = helper_291_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 5980);
    acc = helper_291_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 5981);
    acc = helper_291_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 5982);
    acc
}

pub fn helper_291_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(291);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 9021)
}

pub fn helper_291_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(292);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 9022)
}

pub fn helper_291_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(293);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 9023)
}

pub fn helper_291_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(294);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 9024)
}

pub fn helper_291_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(295);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 9025)
}

pub fn helper_291_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(296);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 9026)
}

pub fn helper_291_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(297);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 9027)
}

pub fn helper_291_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(298);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 9028)
}

pub fn helper_291_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(299);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 9029)
}

pub fn helper_291_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(300);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 9030)
}

pub fn helper_291_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(301);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 9031)
}

pub fn helper_291_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(302);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 9032)
}

pub fn helper_291_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(303);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 9033)
}

pub fn helper_291_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(304);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 9034)
}

pub fn helper_291_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(305);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 9035)
}

pub fn helper_291_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(306);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 9036)
}

pub fn helper_291_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(307);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 9037)
}

pub fn helper_291_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(308);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 9038)
}

pub fn helper_291_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(309);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 9039)
}

pub fn helper_291_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(310);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 9040)
}

pub fn helper_291_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(311);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 9041)
}

pub fn helper_291_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(312);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 9042)
}

pub fn helper_291_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(313);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 9043)
}

pub fn helper_291_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(314);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 9044)
}

pub fn helper_291_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(315);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 9045)
}

pub fn helper_291_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(316);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 9046)
}

pub fn helper_291_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(317);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 9047)
}

pub fn helper_291_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(318);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 9048)
}

pub fn helper_291_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(319);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 9049)
}

pub fn helper_291_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(320);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 9050)
}

pub fn helper_291_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(321);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 9051)
}

pub fn helper_291_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(322);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 9052)
}

pub fn helper_291_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(323);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 9053)
}

pub fn helper_291_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(324);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 9054)
}

pub fn helper_291_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(325);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 9055)
}

pub fn helper_291_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(326);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 9056)
}

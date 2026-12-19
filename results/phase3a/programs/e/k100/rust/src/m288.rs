pub fn mix_288(mut acc: u64) -> u64 {
    acc = acc.wrapping_mul(0x9E3779B97F4A7C15).wrapping_add(305);
    acc = helper_288_0(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 5896);
    acc = helper_288_1(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 5897);
    acc = helper_288_2(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 5898);
    acc = helper_288_3(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 5899);
    acc = helper_288_4(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 5900);
    acc = helper_288_5(acc);
    acc = acc.rotate_left(6).wrapping_add(acc ^ 5901);
    acc = helper_288_6(acc);
    acc = acc.rotate_left(7).wrapping_add(acc ^ 5902);
    acc = helper_288_7(acc);
    acc = acc.rotate_left(8).wrapping_add(acc ^ 5903);
    acc = helper_288_8(acc);
    acc = acc.rotate_left(9).wrapping_add(acc ^ 5904);
    acc = helper_288_9(acc);
    acc = acc.rotate_left(10).wrapping_add(acc ^ 5905);
    acc = helper_288_10(acc);
    acc = acc.rotate_left(11).wrapping_add(acc ^ 5906);
    acc = helper_288_11(acc);
    acc = acc.rotate_left(12).wrapping_add(acc ^ 5907);
    acc = helper_288_12(acc);
    acc = acc.rotate_left(13).wrapping_add(acc ^ 5908);
    acc = helper_288_13(acc);
    acc = acc.rotate_left(14).wrapping_add(acc ^ 5909);
    acc = helper_288_14(acc);
    acc = acc.rotate_left(15).wrapping_add(acc ^ 5910);
    acc = helper_288_15(acc);
    acc = acc.rotate_left(16).wrapping_add(acc ^ 5911);
    acc = helper_288_16(acc);
    acc = acc.rotate_left(17).wrapping_add(acc ^ 5912);
    acc = helper_288_17(acc);
    acc = acc.rotate_left(18).wrapping_add(acc ^ 5913);
    acc = helper_288_18(acc);
    acc = acc.rotate_left(19).wrapping_add(acc ^ 5914);
    acc = helper_288_19(acc);
    acc = acc.rotate_left(20).wrapping_add(acc ^ 5915);
    acc = helper_288_20(acc);
    acc = acc.rotate_left(21).wrapping_add(acc ^ 5916);
    acc = helper_288_21(acc);
    acc = acc.rotate_left(22).wrapping_add(acc ^ 5917);
    acc = helper_288_22(acc);
    acc = acc.rotate_left(23).wrapping_add(acc ^ 5918);
    acc = helper_288_23(acc);
    acc = acc.rotate_left(24).wrapping_add(acc ^ 5919);
    acc = helper_288_24(acc);
    acc = acc.rotate_left(25).wrapping_add(acc ^ 5920);
    acc = helper_288_25(acc);
    acc = acc.rotate_left(26).wrapping_add(acc ^ 5921);
    acc = helper_288_26(acc);
    acc = acc.rotate_left(27).wrapping_add(acc ^ 5922);
    acc = helper_288_27(acc);
    acc = acc.rotate_left(28).wrapping_add(acc ^ 5923);
    acc = helper_288_28(acc);
    acc = acc.rotate_left(29).wrapping_add(acc ^ 5924);
    acc = helper_288_29(acc);
    acc = acc.rotate_left(30).wrapping_add(acc ^ 5925);
    acc = helper_288_30(acc);
    acc = acc.rotate_left(31).wrapping_add(acc ^ 5926);
    acc = helper_288_31(acc);
    acc = acc.rotate_left(1).wrapping_add(acc ^ 5927);
    acc = helper_288_32(acc);
    acc = acc.rotate_left(2).wrapping_add(acc ^ 5928);
    acc = helper_288_33(acc);
    acc = acc.rotate_left(3).wrapping_add(acc ^ 5929);
    acc = helper_288_34(acc);
    acc = acc.rotate_left(4).wrapping_add(acc ^ 5930);
    acc = helper_288_35(acc);
    acc = acc.rotate_left(5).wrapping_add(acc ^ 5931);
    acc
}

pub fn helper_288_0(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(288);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 8928)
}

pub fn helper_288_1(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(289);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 8929)
}

pub fn helper_288_2(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(290);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 8930)
}

pub fn helper_288_3(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(291);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 8931)
}

pub fn helper_288_4(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(292);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 8932)
}

pub fn helper_288_5(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(293);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 8933)
}

pub fn helper_288_6(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(294);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 8934)
}

pub fn helper_288_7(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(295);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 8935)
}

pub fn helper_288_8(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(296);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 8936)
}

pub fn helper_288_9(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(297);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 8937)
}

pub fn helper_288_10(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(298);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 8938)
}

pub fn helper_288_11(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(299);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 8939)
}

pub fn helper_288_12(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(300);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 8940)
}

pub fn helper_288_13(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(301);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 8941)
}

pub fn helper_288_14(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(302);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 8942)
}

pub fn helper_288_15(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(303);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 8943)
}

pub fn helper_288_16(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(304);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 8944)
}

pub fn helper_288_17(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(305);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 8945)
}

pub fn helper_288_18(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(306);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 8946)
}

pub fn helper_288_19(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(307);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 8947)
}

pub fn helper_288_20(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(308);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 8948)
}

pub fn helper_288_21(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(309);
    let z = y.rotate_right(7) ^ x;
    z.wrapping_add(y ^ 8949)
}

pub fn helper_288_22(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(310);
    let z = y.rotate_right(8) ^ x;
    z.wrapping_add(y ^ 8950)
}

pub fn helper_288_23(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(311);
    let z = y.rotate_right(9) ^ x;
    z.wrapping_add(y ^ 8951)
}

pub fn helper_288_24(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(312);
    let z = y.rotate_right(10) ^ x;
    z.wrapping_add(y ^ 8952)
}

pub fn helper_288_25(x: u64) -> u64 {
    let y = x.wrapping_mul(6).wrapping_add(313);
    let z = y.rotate_right(11) ^ x;
    z.wrapping_add(y ^ 8953)
}

pub fn helper_288_26(x: u64) -> u64 {
    let y = x.wrapping_mul(7).wrapping_add(314);
    let z = y.rotate_right(12) ^ x;
    z.wrapping_add(y ^ 8954)
}

pub fn helper_288_27(x: u64) -> u64 {
    let y = x.wrapping_mul(8).wrapping_add(315);
    let z = y.rotate_right(13) ^ x;
    z.wrapping_add(y ^ 8955)
}

pub fn helper_288_28(x: u64) -> u64 {
    let y = x.wrapping_mul(9).wrapping_add(316);
    let z = y.rotate_right(14) ^ x;
    z.wrapping_add(y ^ 8956)
}

pub fn helper_288_29(x: u64) -> u64 {
    let y = x.wrapping_mul(10).wrapping_add(317);
    let z = y.rotate_right(15) ^ x;
    z.wrapping_add(y ^ 8957)
}

pub fn helper_288_30(x: u64) -> u64 {
    let y = x.wrapping_mul(11).wrapping_add(318);
    let z = y.rotate_right(1) ^ x;
    z.wrapping_add(y ^ 8958)
}

pub fn helper_288_31(x: u64) -> u64 {
    let y = x.wrapping_mul(12).wrapping_add(319);
    let z = y.rotate_right(2) ^ x;
    z.wrapping_add(y ^ 8959)
}

pub fn helper_288_32(x: u64) -> u64 {
    let y = x.wrapping_mul(13).wrapping_add(320);
    let z = y.rotate_right(3) ^ x;
    z.wrapping_add(y ^ 8960)
}

pub fn helper_288_33(x: u64) -> u64 {
    let y = x.wrapping_mul(3).wrapping_add(321);
    let z = y.rotate_right(4) ^ x;
    z.wrapping_add(y ^ 8961)
}

pub fn helper_288_34(x: u64) -> u64 {
    let y = x.wrapping_mul(4).wrapping_add(322);
    let z = y.rotate_right(5) ^ x;
    z.wrapping_add(y ^ 8962)
}

pub fn helper_288_35(x: u64) -> u64 {
    let y = x.wrapping_mul(5).wrapping_add(323);
    let z = y.rotate_right(6) ^ x;
    z.wrapping_add(y ^ 8963)
}

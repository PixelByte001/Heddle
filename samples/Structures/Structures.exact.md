<!-- exact translation from Lean 4.35.0 -->

## Declaration `Expr`

Axioms used: none.

```text
[1] the universe Sort 1.
The type (statement) of Expr is [1].
```

## Declaration `instInhabitedExpr`

Axioms used: none.

```text
[1] the constant Inhabited at universe levels (1).
[2] the constant Expr.
[3] [1] applied to [2].
The type (statement) of instInhabitedExpr is [3].
[4] the constant Inhabited.mk at universe levels (1).
[5] [4] applied to [2].
[6] the constant Expr.lit.
[7] the constant OfNat.ofNat at universe levels (0).
[8] the constant Nat.
[9] [7] applied to [8].
[10] the natural number literal 0.
[11] [9] applied to [10].
[12] the constant instOfNatNat.
[13] [12] applied to [10].
[14] [11] applied to [13].
[15] [6] applied to [14].
[16] [5] applied to [15].
The value (proof or definition) of instInhabitedExpr is [16].
```

## Declaration `fill`

Axioms used: Classical.choice, Quot.sound, propext.

```text
[1] the constant UInt8.
[2] the constant Fin.
[3] the constant OfNat.ofNat at universe levels (0).
[4] the constant Nat.
[5] [3] applied to [4].
[6] the natural number literal 5.
[7] [5] applied to [6].
[8] the constant instOfNatNat.
[9] [8] applied to [6].
[10] [7] applied to [9].
[11] [2] applied to [10].
[12] the constant Float.
[13] the constant Prod at universe levels (0, 0).
[14] [13] applied to [1].
[15] [13] applied to [11].
[16] [15] applied to [12].
[17] [14] applied to [16].
[18] for every explicit argument "f" of type [12], the type [17].
[19] for every explicit argument "y" of type [11], the type [18].
[20] for every explicit argument "x" of type [1], the type [19].
The type (statement) of fill is [20].
[21] the constant Prod.mk at universe levels (0, 0).
[22] [21] applied to [1].
[23] [22] applied to [16].
[24] the constant HAdd.hAdd at universe levels (0, 0, 0).
[25] [24] applied to [1].
[26] [25] applied to [1].
[27] [26] applied to [1].
[28] the constant instHAdd at universe levels (0).
[29] [28] applied to [1].
[30] the constant instAddUInt8.
[31] [29] applied to [30].
[32] [27] applied to [31].
[33] the variable bound 2 binders out (0 = nearest).
[34] [32] applied to [33].
[35] [3] applied to [1].
[36] the natural number literal 1.
[37] [35] applied to [36].
[38] the constant UInt8.instOfNat.
[39] [38] applied to [36].
[40] [37] applied to [39].
[41] [34] applied to [40].
[42] [23] applied to [41].
[43] [21] applied to [11].
[44] [43] applied to [12].
[45] the constant HMul.hMul at universe levels (0, 0, 0).
[46] [45] applied to [11].
[47] [46] applied to [11].
[48] [47] applied to [11].
[49] the constant instHMul at universe levels (0).
[50] [49] applied to [11].
[51] the constant Fin.instMul.
[52] [51] applied to [10].
[53] [50] applied to [52].
[54] [48] applied to [53].
[55] the variable bound 1 binders out (0 = nearest).
[56] [54] applied to [55].
[57] [56] applied to [55].
[58] [44] applied to [57].
[59] the constant HDiv.hDiv at universe levels (0, 0, 0).
[60] [59] applied to [12].
[61] [60] applied to [12].
[62] [61] applied to [12].
[63] the constant instHDiv at universe levels (0).
[64] [63] applied to [12].
[65] the constant instDivFloat.
[66] [64] applied to [65].
[67] [62] applied to [66].
[68] the variable bound 0 binders out (0 = nearest).
[69] [67] applied to [68].
[70] the constant OfScientific.ofScientific at universe levels (0).
[71] [70] applied to [12].
[72] the constant instOfScientificFloat.
[73] [71] applied to [72].
[74] the natural number literal 25.
[75] [73] applied to [74].
[76] the constant Bool.true.
[77] [75] applied to [76].
[78] [77] applied to [36].
[79] [69] applied to [78].
[80] [58] applied to [79].
[81] [42] applied to [80].
[82] the function of one explicit argument "f" of type [12], returning [81].
[83] the function of one explicit argument "y" of type [11], returning [82].
[84] the function of one explicit argument "x" of type [1], returning [83].
The value (proof or definition) of fill is [84].
```

## Declaration `fib`

Axioms used: none.

```text
[1] the constant Nat.
[2] for every explicit argument "n" of type [1], the type [1].
The type (statement) of fib is [2].
[3] the constant Nat.brecOn at universe levels (1).
[4] the function of one explicit argument "x._@.Init.Prelude.427477602._hygCtx._hyg.10" of type [1], returning [1].
[5] [3] applied to [4].
[6] the variable bound 0 binders out (0 = nearest).
[7] [5] applied to [6].
[8] the constant fib._f.
[9] [7] applied to [8].
[10] the function of one explicit argument "x._@.Structures.632112219._hygCtx._hyg.5" of type [1], returning [9].
The value (proof or definition) of fib is [10].
```

## Declaration `Pos`

Axioms used: none.

```text
[1] the universe Sort 1.
The type (statement) of Pos is [1].
```

## Declaration `classical_choice`

Axioms used: Classical.choice.

```text
[1] the constant Nat.
[2] the universe Sort 0.
[3] for every explicit argument "a._@._internal._hyg.0" of type [1], the type [2].
[4] the constant Exists at universe levels (1).
[5] [4] applied to [1].
[6] the variable bound 1 binders out (0 = nearest).
[7] the variable bound 0 binders out (0 = nearest).
[8] [6] applied to [7].
[9] the function of one explicit argument "n._@.Init.Prelude.427477602._hygCtx._hyg.38" of type [1], returning [8].
[10] [5] applied to [9].
[11] the constant Classical.choose at universe levels (1).
[12] [11] applied to [1].
[13] [12] applied to [6].
[14] [13] applied to [7].
[15] [6] applied to [14].
[16] for every explicit argument "h" of type [10], the type [15].
[17] for every explicit argument "p" of type [3], the type [16].
The type (statement) of classical_choice is [17].
[18] the constant Classical.choose_spec at universe levels (1).
[19] [18] applied to [1].
[20] [19] applied to [6].
[21] [20] applied to [7].
[22] the function of one explicit argument "h" of type [10], returning [21].
[23] the function of one explicit argument "p" of type [3], returning [22].
The value (proof or definition) of classical_choice is [23].
```

## Declaration `sumTo.go`

Axioms used: none.

```text
[1] the constant Nat.
[2] for every explicit argument "n" of type [1], the type [1].
[3] for every explicit argument "a._@._internal._hyg.0" of type [1], the type [2].
The type (statement) of sumTo.go is [3].
[4] the constant Nat.brecOn at universe levels (1).
[5] the function of one explicit argument "x._@.Init.Prelude.2314059840._hygCtx._hyg.14" of type [1], returning [2].
[6] [4] applied to [5].
[7] the variable bound 1 binders out (0 = nearest).
[8] [6] applied to [7].
[9] the constant sumTo.go._f.
[10] [8] applied to [9].
[11] the variable bound 0 binders out (0 = nearest).
[12] [10] applied to [11].
[13] the function of one explicit argument "a._@._internal._hyg.0" of type [1], returning [12].
[14] the function of one explicit argument "a._@._internal._hyg.0" of type [1], returning [13].
The value (proof or definition) of sumTo.go is [14].
```

## Declaration `sumTo`

Axioms used: none.

```text
[1] the constant Nat.
[2] for every explicit argument "n" of type [1], the type [1].
The type (statement) of sumTo is [2].
[3] the constant sumTo.go.
[4] the variable bound 0 binders out (0 = nearest).
[5] [3] applied to [4].
[6] the constant OfNat.ofNat at universe levels (0).
[7] [6] applied to [1].
[8] the natural number literal 0.
[9] [7] applied to [8].
[10] the constant instOfNatNat.
[11] [10] applied to [8].
[12] [9] applied to [11].
[13] [5] applied to [12].
[14] the function of one explicit argument "n" of type [1], returning [13].
The value (proof or definition) of sumTo is [14].
```

## Declaration `Expr.eval`

Axioms used: none.

```text
[1] the constant Expr.
[2] the constant Nat.
[3] for every explicit argument "a._@._internal._hyg.0" of type [1], the type [2].
The type (statement) of Expr.eval is [3].
[4] the constant Expr.brecOn at universe levels (1).
[5] the function of one explicit argument "x._@.Structures.4028165292._hygCtx._hyg.5" of type [1], returning [2].
[6] [4] applied to [5].
[7] the variable bound 0 binders out (0 = nearest).
[8] [6] applied to [7].
[9] the constant Expr.eval._f.
[10] [8] applied to [9].
[11] the function of one explicit argument "x._@.Structures.4028165292._hygCtx._hyg.5" of type [1], returning [10].
The value (proof or definition) of Expr.eval is [11].
```

## Declaration `Expr.swap`

Axioms used: none.

```text
[1] the constant Expr.
[2] for every explicit argument "b" of type [1], the type [1].
The type (statement) of Expr.swap is [2].
[3] the constant Expr.brecOn at universe levels (1).
[4] the function of one explicit argument "x._@.Structures.2605673588._hygCtx._hyg.5" of type [1], returning [1].
[5] [3] applied to [4].
[6] the variable bound 0 binders out (0 = nearest).
[7] [5] applied to [6].
[8] the constant Expr.swap._f.
[9] [7] applied to [8].
[10] the function of one explicit argument "x._@.Structures.2605673588._hygCtx._hyg.5" of type [1], returning [9].
The value (proof or definition) of Expr.swap is [10].
```

## Declaration `Expr.eval_swap`

Axioms used: propext.

```text
[1] the constant Expr.
[2] the constant Eq at universe levels (1).
[3] the constant Nat.
[4] [2] applied to [3].
[5] the constant Expr.eval.
[6] the constant Expr.swap.
[7] the variable bound 0 binders out (0 = nearest).
[8] [6] applied to [7].
[9] [5] applied to [8].
[10] [4] applied to [9].
[11] [5] applied to [7].
[12] [10] applied to [11].
[13] for every explicit argument "e" of type [1], the type [12].
The type (statement) of Expr.eval_swap is [13].
[14] the constant Expr.rec at universe levels (0).
[15] the function of one explicit argument "e" of type [1], returning [12].
[16] [14] applied to [15].
[17] the constant Eq.refl at universe levels (1).
[18] [17] applied to [3].
[19] the constant Expr.lit.
[20] [19] applied to [7].
[21] [6] applied to [20].
[22] [5] applied to [21].
[23] [18] applied to [22].
[24] the function of one explicit argument "n" of type [3], returning [23].
[25] [16] applied to [24].
[26] the variable bound 1 binders out (0 = nearest).
[27] [6] applied to [26].
[28] [5] applied to [27].
[29] [4] applied to [28].
[30] [5] applied to [26].
[31] [29] applied to [30].
[32] the constant of_eq_true.
[33] the constant Expr.add.
[34] the variable bound 3 binders out (0 = nearest).
[35] [33] applied to [34].
[36] the variable bound 2 binders out (0 = nearest).
[37] [35] applied to [36].
[38] [6] applied to [37].
[39] [5] applied to [38].
[40] [4] applied to [39].
[41] the constant HAdd.hAdd at universe levels (0, 0, 0).
[42] [41] applied to [3].
[43] [42] applied to [3].
[44] [43] applied to [3].
[45] the constant instHAdd at universe levels (0).
[46] [45] applied to [3].
[47] the constant instAddNat.
[48] [46] applied to [47].
[49] [44] applied to [48].
[50] [5] applied to [34].
[51] [49] applied to [50].
[52] [5] applied to [36].
[53] [51] applied to [52].
[54] [40] applied to [53].
[55] [32] applied to [54].
[56] the constant Eq.trans at universe levels (1).
[57] the universe Sort 0.
[58] [56] applied to [57].
[59] [58] applied to [54].
[60] [4] applied to [52].
[61] [60] applied to [52].
[62] [59] applied to [61].
[63] the constant True.
[64] [62] applied to [63].
[65] [4] applied to [53].
[66] [65] applied to [53].
[67] [59] applied to [66].
[68] [67] applied to [61].
[69] the constant congrFun' at universe levels (1, 1).
[70] [69] applied to [3].
[71] [70] applied to [57].
[72] [71] applied to [40].
[73] [72] applied to [65].
[74] the constant congrArg at universe levels (1, 1).
[75] [74] applied to [3].
[76] for every explicit argument "a._@._internal._hyg.0" of type [3], the type [57].
[77] [75] applied to [76].
[78] [77] applied to [39].
[79] [78] applied to [53].
[80] [79] applied to [4].
[81] [56] applied to [3].
[82] [6] applied to [36].
[83] [33] applied to [82].
[84] [6] applied to [34].
[85] [83] applied to [84].
[86] [5] applied to [85].
[87] [81] applied to [86].
[88] [5] applied to [82].
[89] [49] applied to [88].
[90] [5] applied to [84].
[91] [89] applied to [90].
[92] [87] applied to [91].
[93] [92] applied to [53].
[94] the constant Expr.eval.eq_2.
[95] [94] applied to [82].
[96] [95] applied to [84].
[97] [93] applied to [96].
[98] [81] applied to [91].
[99] [49] applied to [52].
[100] [99] applied to [50].
[101] [98] applied to [100].
[102] [101] applied to [53].
[103] the constant congr at universe levels (1, 1).
[104] [103] applied to [3].
[105] [104] applied to [3].
[106] [105] applied to [89].
[107] [106] applied to [99].
[108] [107] applied to [90].
[109] [108] applied to [50].
[110] for every explicit argument "n" of type [3], the type [3].
[111] [75] applied to [110].
[112] [111] applied to [88].
[113] [112] applied to [52].
[114] [113] applied to [49].
[115] [114] applied to [7].
[116] [109] applied to [115].
[117] [116] applied to [26].
[118] [102] applied to [117].
[119] the constant Nat.add_comm.
[120] [119] applied to [52].
[121] [120] applied to [50].
[122] [118] applied to [121].
[123] [97] applied to [122].
[124] [80] applied to [123].
[125] [73] applied to [124].
[126] [125] applied to [53].
[127] [68] applied to [126].
[128] the constant Nat.add_left_cancel_iff._simp_1.
[129] [128] applied to [52].
[130] [129] applied to [52].
[131] [130] applied to [50].
[132] [127] applied to [131].
[133] [64] applied to [132].
[134] the constant eq_self at universe levels (1).
[135] [134] applied to [3].
[136] [135] applied to [52].
[137] [133] applied to [136].
[138] [55] applied to [137].
[139] the function of one explicit argument "ihb" of type [31], returning [138].
[140] the function of one explicit argument "iha" of type [31], returning [139].
[141] the function of one explicit argument "b" of type [1], returning [140].
[142] the function of one explicit argument "a" of type [1], returning [141].
[143] [25] applied to [142].
[144] the constant Expr.mul.
[145] [144] applied to [34].
[146] [145] applied to [36].
[147] [6] applied to [146].
[148] [5] applied to [147].
[149] [4] applied to [148].
[150] the constant HMul.hMul at universe levels (0, 0, 0).
[151] [150] applied to [3].
[152] [151] applied to [3].
[153] [152] applied to [3].
[154] the constant instHMul at universe levels (0).
[155] [154] applied to [3].
[156] the constant instMulNat.
[157] [155] applied to [156].
[158] [153] applied to [157].
[159] [158] applied to [50].
[160] [159] applied to [52].
[161] [149] applied to [160].
[162] [32] applied to [161].
[163] [58] applied to [161].
[164] [4] applied to [160].
[165] [164] applied to [160].
[166] [163] applied to [165].
[167] [166] applied to [63].
[168] [71] applied to [149].
[169] [168] applied to [164].
[170] [77] applied to [148].
[171] [170] applied to [160].
[172] [171] applied to [4].
[173] [144] applied to [82].
[174] [173] applied to [84].
[175] [5] applied to [174].
[176] [81] applied to [175].
[177] [158] applied to [88].
[178] [177] applied to [90].
[179] [176] applied to [178].
[180] [179] applied to [160].
[181] the constant Expr.eval.eq_3.
[182] [181] applied to [82].
[183] [182] applied to [84].
[184] [180] applied to [183].
[185] [81] applied to [178].
[186] [158] applied to [52].
[187] [186] applied to [50].
[188] [185] applied to [187].
[189] [188] applied to [160].
[190] [105] applied to [177].
[191] [190] applied to [186].
[192] [191] applied to [90].
[193] [192] applied to [50].
[194] [113] applied to [158].
[195] [194] applied to [7].
[196] [193] applied to [195].
[197] [196] applied to [26].
[198] [189] applied to [197].
[199] the constant Nat.mul_comm.
[200] [199] applied to [52].
[201] [200] applied to [50].
[202] [198] applied to [201].
[203] [184] applied to [202].
[204] [172] applied to [203].
[205] [169] applied to [204].
[206] [205] applied to [160].
[207] [167] applied to [206].
[208] [135] applied to [160].
[209] [207] applied to [208].
[210] [162] applied to [209].
[211] the function of one explicit argument "ihb" of type [31], returning [210].
[212] the function of one explicit argument "iha" of type [31], returning [211].
[213] the function of one explicit argument "b" of type [1], returning [212].
[214] the function of one explicit argument "a" of type [1], returning [213].
[215] [143] applied to [214].
[216] [215] applied to [7].
[217] the function of one explicit argument "e" of type [1], returning [216].
The value (proof or definition) of Expr.eval_swap is [217].
```

## Declaration `od_all`

Axioms used: Quot.sound, propext.

```text
[1] the constant Nat.
[2] the constant Or.
[3] the constant Eq at universe levels (1).
[4] [3] applied to [1].
[5] the constant HMod.hMod at universe levels (0, 0, 0).
[6] [5] applied to [1].
[7] [6] applied to [1].
[8] [7] applied to [1].
[9] the constant instHMod at universe levels (0).
[10] [9] applied to [1].
[11] the constant Nat.instMod.
[12] [10] applied to [11].
[13] [8] applied to [12].
[14] the variable bound 0 binders out (0 = nearest).
[15] [13] applied to [14].
[16] the constant OfNat.ofNat at universe levels (0).
[17] [16] applied to [1].
[18] the natural number literal 2.
[19] [17] applied to [18].
[20] the constant instOfNatNat.
[21] [20] applied to [18].
[22] [19] applied to [21].
[23] [15] applied to [22].
[24] [4] applied to [23].
[25] the natural number literal 0.
[26] [17] applied to [25].
[27] [20] applied to [25].
[28] [26] applied to [27].
[29] [24] applied to [28].
[30] [2] applied to [29].
[31] the natural number literal 1.
[32] [17] applied to [31].
[33] [20] applied to [31].
[34] [32] applied to [33].
[35] [24] applied to [34].
[36] [30] applied to [35].
[37] for every explicit argument "n" of type [1], the type [36].
The type (statement) of od_all is [37].
[38] the constant Nat.brecOn at universe levels (0).
[39] the constant And.
[40] [39] applied to [36].
[41] [40] applied to [36].
[42] the function of one explicit argument "t" of type [1], returning [41].
[43] [38] applied to [42].
[44] [43] applied to [14].
[45] the constant Nat.below at universe levels (0).
[46] [45] applied to [42].
[47] [46] applied to [14].
[48] the constant And.intro.
[49] the variable bound 1 binders out (0 = nearest).
[50] [13] applied to [49].
[51] [50] applied to [22].
[52] [4] applied to [51].
[53] [52] applied to [28].
[54] [2] applied to [53].
[55] [52] applied to [34].
[56] [54] applied to [55].
[57] [48] applied to [56].
[58] [57] applied to [56].
[59] the constant ev_all._f.
[60] [59] applied to [49].
[61] [60] applied to [14].
[62] [58] applied to [61].
[63] the constant od_all._f.
[64] [63] applied to [49].
[65] [64] applied to [14].
[66] [62] applied to [65].
[67] the function of one explicit argument "f" of type [47], returning [66].
[68] the function of one explicit argument "t" of type [1], returning [67].
[69] [44] applied to [68].
[70] field number 1 (counting from 0) of the And structure [69].
[71] the function of one explicit argument "x._@.Structures.2477502514._hygCtx._hyg.103" of type [1], returning [70].
The value (proof or definition) of od_all is [71].
```

## Declaration `Injective`

Axioms used: none.

Universe parameters: u, v.

```text
[1] the universe Sort u.
[2] the universe Sort v.
[3] the variable bound 1 binders out (0 = nearest).
[4] for every explicit argument "a._@._internal._hyg.0" of type [3], the type [3].
[5] the universe Sort 0.
[6] for every explicit argument "f" of type [4], the type [5].
[7] for every implicit argument "β" of type [2], the type [6].
[8] for every implicit argument "α" of type [1], the type [7].
The type (statement) of Injective is [8].
[9] the variable bound 2 binders out (0 = nearest).
[10] the variable bound 3 binders out (0 = nearest).
[11] the constant Eq at universe levels (v).
[12] [11] applied to [10].
[13] [9] applied to [3].
[14] [12] applied to [13].
[15] the variable bound 0 binders out (0 = nearest).
[16] [9] applied to [15].
[17] [14] applied to [16].
[18] the constant Eq at universe levels (u).
[19] the variable bound 5 binders out (0 = nearest).
[20] [18] applied to [19].
[21] [20] applied to [9].
[22] [21] applied to [3].
[23] for every explicit argument "a._@._internal._hyg.0" of type [17], the type [22].
[24] for every strict implicit argument "b" of type [10], the type [23].
[25] for every strict implicit argument "a" of type [9], the type [24].
[26] the function of one explicit argument "f" of type [4], returning [25].
[27] the function of one implicit argument "β" of type [2], returning [26].
[28] the function of one implicit argument "α" of type [1], returning [27].
The value (proof or definition) of Injective is [28].
```

## Declaration `Injective.comp`

Axioms used: none.

Universe parameters: u_1, u_2, u_3.

```text
[1] the universe Sort u_1.
[2] the universe Sort u_2.
[3] the universe Sort u_3.
[4] the variable bound 1 binders out (0 = nearest).
[5] for every explicit argument "a._@._internal._hyg.0" of type [4], the type [4].
[6] the variable bound 3 binders out (0 = nearest).
[7] for every explicit argument "a._@._internal._hyg.0" of type [6], the type [6].
[8] the constant Injective at universe levels (u_2, u_3).
[9] [8] applied to [6].
[10] the variable bound 2 binders out (0 = nearest).
[11] [9] applied to [10].
[12] [11] applied to [4].
[13] the constant Injective at universe levels (u_1, u_2).
[14] the variable bound 5 binders out (0 = nearest).
[15] [13] applied to [14].
[16] the variable bound 4 binders out (0 = nearest).
[17] [15] applied to [16].
[18] [17] applied to [4].
[19] the constant Injective at universe levels (u_1, u_3).
[20] the variable bound 6 binders out (0 = nearest).
[21] [19] applied to [20].
[22] [21] applied to [16].
[23] the constant Function.comp at universe levels (u_1, u_2, u_3).
[24] [23] applied to [20].
[25] [24] applied to [14].
[26] [25] applied to [16].
[27] [26] applied to [6].
[28] [27] applied to [10].
[29] [22] applied to [28].
[30] for every explicit argument "hf" of type [18], the type [29].
[31] for every explicit argument "hg" of type [12], the type [30].
[32] for every implicit argument "f" of type [7], the type [31].
[33] for every implicit argument "g" of type [5], the type [32].
[34] for every implicit argument "γ" of type [3], the type [33].
[35] for every implicit argument "β" of type [2], the type [34].
[36] for every implicit argument "α" of type [1], the type [35].
The type (statement) of Injective.comp is [36].
[37] the variable bound 7 binders out (0 = nearest).
[38] the constant Eq at universe levels (u_3).
[39] [38] applied to [20].
[40] the variable bound 8 binders out (0 = nearest).
[41] [23] applied to [40].
[42] [41] applied to [37].
[43] [42] applied to [20].
[44] [43] applied to [14].
[45] [44] applied to [16].
[46] [45] applied to [4].
[47] [39] applied to [46].
[48] the variable bound 0 binders out (0 = nearest).
[49] [45] applied to [48].
[50] [47] applied to [49].
[51] [6] applied to [10].
[52] [51] applied to [4].
[53] [14] applied to [10].
[54] [16] applied to [53].
[55] [14] applied to [4].
[56] [54] applied to [55].
[57] [56] applied to [48].
[58] [52] applied to [57].
[59] the function of one explicit argument "h" of type [50], returning [58].
[60] the function of one explicit argument "x._@.Structures.1109371310._hygCtx._hyg.27" of type [37], returning [59].
[61] the function of one explicit argument "x._@.Structures.1109371310._hygCtx._hyg.25" of type [20], returning [60].
[62] the function of one explicit argument "hf" of type [18], returning [61].
[63] the function of one explicit argument "hg" of type [12], returning [62].
[64] the function of one implicit argument "f" of type [7], returning [63].
[65] the function of one implicit argument "g" of type [5], returning [64].
[66] the function of one implicit argument "γ" of type [3], returning [65].
[67] the function of one implicit argument "β" of type [2], returning [66].
[68] the function of one implicit argument "α" of type [1], returning [67].
The value (proof or definition) of Injective.comp is [68].
```

## Declaration `Group'`

Axioms used: none.

Universe parameters: u.

```text
[1] the universe Sort (u+1).
[2] for every explicit argument "α" of type [1], the type [1].
The type (statement) of Group' is [2].
```

## Declaration `Group'.mul_one`

Axioms used: propext.

Universe parameters: u_1.

```text
[1] the universe Sort (u_1+1).
[2] the constant Group' at universe levels (u_1).
[3] the variable bound 0 binders out (0 = nearest).
[4] [2] applied to [3].
[5] the variable bound 1 binders out (0 = nearest).
[6] the constant Eq at universe levels ((u_1+1)).
[7] the variable bound 2 binders out (0 = nearest).
[8] [6] applied to [7].
[9] the constant Group'.mul at universe levels (u_1).
[10] [9] applied to [7].
[11] [10] applied to [5].
[12] [11] applied to [3].
[13] the constant Group'.one at universe levels (u_1).
[14] [13] applied to [7].
[15] [14] applied to [5].
[16] [12] applied to [15].
[17] [8] applied to [16].
[18] [17] applied to [3].
[19] for every explicit argument "a" of type [5], the type [18].
[20] for every explicit argument "g" of type [4], the type [19].
[21] for every implicit argument "G" of type [1], the type [20].
The type (statement) of Group'.mul_one is [21].
[22] the constant Group'.inv at universe levels (u_1).
[23] [22] applied to [7].
[24] [23] applied to [5].
[25] [24] applied to [3].
[26] [12] applied to [25].
[27] [8] applied to [26].
[28] [27] applied to [15].
[29] the constant Trans.trans at universe levels (0, 0, 0, (u_1+1), (u_1+1), (u_1+1)).
[30] [29] applied to [7].
[31] [30] applied to [7].
[32] [31] applied to [7].
[33] [32] applied to [8].
[34] [33] applied to [8].
[35] [34] applied to [8].
[36] the constant instTransEq at universe levels (0, (u_1+1), (u_1+1)).
[37] [36] applied to [7].
[38] [37] applied to [7].
[39] [38] applied to [8].
[40] [35] applied to [39].
[41] [40] applied to [26].
[42] [24] applied to [25].
[43] [11] applied to [42].
[44] [11] applied to [25].
[45] [44] applied to [3].
[46] [11] applied to [45].
[47] [46] applied to [25].
[48] [43] applied to [47].
[49] [41] applied to [48].
[50] [49] applied to [15].
[51] [43] applied to [25].
[52] [11] applied to [51].
[53] [52] applied to [26].
[54] [41] applied to [53].
[55] [54] applied to [48].
[56] [11] applied to [15].
[57] [56] applied to [26].
[58] [41] applied to [57].
[59] [58] applied to [53].
[60] the constant Eq.symm at universe levels ((u_1+1)).
[61] [60] applied to [7].
[62] [61] applied to [57].
[63] [62] applied to [26].
[64] the constant Group'.one_mul at universe levels (u_1).
[65] [64] applied to [7].
[66] [65] applied to [5].
[67] [66] applied to [26].
[68] [63] applied to [67].
[69] [59] applied to [68].
[70] the constant Eq.mpr at universe levels (0).
[71] [8] applied to [57].
[72] [71] applied to [53].
[73] [70] applied to [72].
[74] [71] applied to [57].
[75] [73] applied to [74].
[76] the constant id at universe levels (0).
[77] the constant Eq at universe levels (1).
[78] the universe Sort 0.
[79] [77] applied to [78].
[80] [79] applied to [72].
[81] [80] applied to [74].
[82] [76] applied to [81].
[83] the constant congrArg at universe levels ((u_1+1), 1).
[84] [83] applied to [7].
[85] [84] applied to [78].
[86] [85] applied to [51].
[87] [86] applied to [15].
[88] the variable bound 3 binders out (0 = nearest).
[89] [6] applied to [88].
[90] [9] applied to [88].
[91] [90] applied to [7].
[92] [13] applied to [88].
[93] [92] applied to [7].
[94] [91] applied to [93].
[95] [91] applied to [5].
[96] [22] applied to [88].
[97] [96] applied to [7].
[98] [97] applied to [5].
[99] [95] applied to [98].
[100] [94] applied to [99].
[101] [89] applied to [100].
[102] [91] applied to [3].
[103] [102] applied to [99].
[104] [101] applied to [103].
[105] the function of one explicit argument "_a" of type [7], returning [104].
[106] [87] applied to [105].
[107] the constant Group'.inv_mul at universe levels (u_1).
[108] [107] applied to [7].
[109] [108] applied to [5].
[110] [109] applied to [25].
[111] [106] applied to [110].
[112] [82] applied to [111].
[113] [75] applied to [112].
[114] the constant Eq.refl at universe levels ((u_1+1)).
[115] [114] applied to [7].
[116] [115] applied to [57].
[117] [113] applied to [116].
[118] [69] applied to [117].
[119] [55] applied to [118].
[120] the constant of_eq_true.
[121] [8] applied to [53].
[122] [121] applied to [48].
[123] [120] applied to [122].
[124] the constant Eq.trans at universe levels (1).
[125] [124] applied to [78].
[126] [125] applied to [122].
[127] [44] applied to [26].
[128] [43] applied to [127].
[129] [8] applied to [128].
[130] [129] applied to [128].
[131] [126] applied to [130].
[132] the constant True.
[133] [131] applied to [132].
[134] the constant congr at universe levels ((u_1+1), 1).
[135] [134] applied to [7].
[136] [135] applied to [78].
[137] [136] applied to [121].
[138] [137] applied to [129].
[139] [138] applied to [48].
[140] [139] applied to [128].
[141] the constant congrArg at universe levels ((u_1+1), (u_1+1)).
[142] [141] applied to [7].
[143] for every explicit argument "a._@._internal._hyg.0" of type [7], the type [78].
[144] [142] applied to [143].
[145] [144] applied to [53].
[146] [145] applied to [128].
[147] [146] applied to [8].
[148] the variable bound 4 binders out (0 = nearest).
[149] the constant Group'.mul_assoc at universe levels (u_1).
[150] the variable bound 5 binders out (0 = nearest).
[151] [149] applied to [150].
[152] [151] applied to [148].
[153] [152] applied to [7].
[154] [153] applied to [5].
[155] [154] applied to [3].
[156] the function of one explicit argument "c" of type [148], returning [155].
[157] the function of one explicit argument "b" of type [88], returning [156].
[158] the function of one explicit argument "a" of type [7], returning [157].
[159] [158] applied to [42].
[160] [159] applied to [25].
[161] [160] applied to [26].
[162] [147] applied to [161].
[163] [140] applied to [162].
[164] [142] applied to [7].
[165] [164] applied to [47].
[166] [165] applied to [127].
[167] [166] applied to [43].
[168] [158] applied to [25].
[169] [168] applied to [3].
[170] [169] applied to [25].
[171] [167] applied to [170].
[172] [163] applied to [171].
[173] [133] applied to [172].
[174] the constant eq_self at universe levels ((u_1+1)).
[175] [174] applied to [7].
[176] [175] applied to [128].
[177] [173] applied to [176].
[178] [123] applied to [177].
[179] [119] applied to [178].
[180] [50] applied to [179].
[181] [8] applied to [48].
[182] [181] applied to [15].
[183] [70] applied to [182].
[184] [56] applied to [25].
[185] [43] applied to [184].
[186] [8] applied to [185].
[187] [186] applied to [15].
[188] [183] applied to [187].
[189] [79] applied to [182].
[190] [189] applied to [187].
[191] [76] applied to [190].
[192] [85] applied to [45].
[193] [192] applied to [15].
[194] [97] applied to [98].
[195] [91] applied to [194].
[196] [102] applied to [98].
[197] [195] applied to [196].
[198] [89] applied to [197].
[199] [198] applied to [93].
[200] the function of one explicit argument "_a" of type [7], returning [199].
[201] [193] applied to [200].
[202] [109] applied to [3].
[203] [201] applied to [202].
[204] [191] applied to [203].
[205] [188] applied to [204].
[206] [70] applied to [187].
[207] [8] applied to [51].
[208] [207] applied to [15].
[209] [206] applied to [208].
[210] [79] applied to [187].
[211] [210] applied to [208].
[212] [76] applied to [211].
[213] [85] applied to [184].
[214] [213] applied to [25].
[215] [195] applied to [3].
[216] [89] applied to [215].
[217] [216] applied to [93].
[218] the function of one explicit argument "_a" of type [7], returning [217].
[219] [214] applied to [218].
[220] [66] applied to [25].
[221] [219] applied to [220].
[222] [212] applied to [221].
[223] [209] applied to [222].
[224] [70] applied to [208].
[225] [8] applied to [15].
[226] [225] applied to [15].
[227] [224] applied to [226].
[228] [79] applied to [208].
[229] [228] applied to [226].
[230] [76] applied to [229].
[231] [89] applied to [3].
[232] [231] applied to [93].
[233] the function of one explicit argument "_a" of type [7], returning [232].
[234] [87] applied to [233].
[235] [234] applied to [110].
[236] [230] applied to [235].
[237] [227] applied to [236].
[238] [115] applied to [15].
[239] [237] applied to [238].
[240] [223] applied to [239].
[241] [205] applied to [240].
[242] [180] applied to [241].
[243] [95] applied to [93].
[244] [89] applied to [243].
[245] [244] applied to [5].
[246] [70] applied to [245].
[247] [91] applied to [98].
[248] [247] applied to [5].
[249] [95] applied to [248].
[250] [89] applied to [249].
[251] [250] applied to [5].
[252] [246] applied to [251].
[253] [79] applied to [245].
[254] [253] applied to [251].
[255] [76] applied to [254].
[256] [83] applied to [88].
[257] [256] applied to [78].
[258] [257] applied to [93].
[259] [258] applied to [248].
[260] [6] applied to [148].
[261] [9] applied to [148].
[262] [261] applied to [88].
[263] [262] applied to [7].
[264] [263] applied to [3].
[265] [260] applied to [264].
[266] [265] applied to [7].
[267] the function of one explicit argument "_a" of type [88], returning [266].
[268] [259] applied to [267].
[269] [60] applied to [88].
[270] [269] applied to [248].
[271] [270] applied to [93].
[272] [107] applied to [88].
[273] [272] applied to [7].
[274] [273] applied to [5].
[275] [271] applied to [274].
[276] [268] applied to [275].
[277] [255] applied to [276].
[278] [252] applied to [277].
[279] [70] applied to [251].
[280] [91] applied to [99].
[281] [280] applied to [5].
[282] [89] applied to [281].
[283] [282] applied to [5].
[284] [279] applied to [283].
[285] [79] applied to [251].
[286] [285] applied to [283].
[287] [76] applied to [286].
[288] [257] applied to [249].
[289] [288] applied to [281].
[290] [260] applied to [3].
[291] [290] applied to [7].
[292] the function of one explicit argument "_a" of type [88], returning [291].
[293] [289] applied to [292].
[294] [269] applied to [281].
[295] [294] applied to [249].
[296] [149] applied to [88].
[297] [296] applied to [7].
[298] [297] applied to [5].
[299] [298] applied to [98].
[300] [299] applied to [5].
[301] [295] applied to [300].
[302] [293] applied to [301].
[303] [287] applied to [302].
[304] [284] applied to [303].
[305] [70] applied to [283].
[306] [94] applied to [5].
[307] [89] applied to [306].
[308] [307] applied to [5].
[309] [305] applied to [308].
[310] [79] applied to [283].
[311] [310] applied to [308].
[312] [76] applied to [311].
[313] [257] applied to [99].
[314] [313] applied to [93].
[315] [262] applied to [3].
[316] [315] applied to [7].
[317] [260] applied to [316].
[318] [317] applied to [7].
[319] the function of one explicit argument "_a" of type [88], returning [318].
[320] [314] applied to [319].
[321] [320] applied to [3].
[322] [312] applied to [321].
[323] [309] applied to [322].
[324] [70] applied to [308].
[325] [89] applied to [5].
[326] [325] applied to [5].
[327] [324] applied to [326].
[328] [79] applied to [308].
[329] [328] applied to [326].
[330] [76] applied to [329].
[331] [257] applied to [306].
[332] [331] applied to [5].
[333] [332] applied to [292].
[334] [64] applied to [88].
[335] [334] applied to [7].
[336] [335] applied to [5].
[337] [333] applied to [336].
[338] [330] applied to [337].
[339] [327] applied to [338].
[340] [114] applied to [88].
[341] [340] applied to [5].
[342] [339] applied to [341].
[343] [323] applied to [342].
[344] [304] applied to [343].
[345] [278] applied to [344].
[346] letting "h" of type [28] be [242], the term [345].
[347] the function of one explicit argument "a" of type [5], returning [346].
[348] the function of one explicit argument "g" of type [4], returning [347].
[349] the function of one implicit argument "G" of type [1], returning [348].
The value (proof or definition) of Group'.mul_one is [349].
```

## Declaration `pick`

Axioms used: Classical.choice.

```text
[1] the constant Exists at universe levels (1).
[2] the constant Nat.
[3] [1] applied to [2].
[4] the constant GT.gt at universe levels (0).
[5] [4] applied to [2].
[6] the constant instLTNat.
[7] [5] applied to [6].
[8] the variable bound 0 binders out (0 = nearest).
[9] [7] applied to [8].
[10] the constant OfNat.ofNat at universe levels (0).
[11] [10] applied to [2].
[12] the natural number literal 5.
[13] [11] applied to [12].
[14] the constant instOfNatNat.
[15] [14] applied to [12].
[16] [13] applied to [15].
[17] [9] applied to [16].
[18] the function of one explicit argument "n" of type [2], returning [17].
[19] [3] applied to [18].
[20] for every explicit argument "h" of type [19], the type [2].
The type (statement) of pick is [20].
[21] the constant Classical.choose at universe levels (1).
[22] [21] applied to [2].
[23] [22] applied to [18].
[24] [23] applied to [8].
[25] the function of one explicit argument "h" of type [19], returning [24].
The value (proof or definition) of pick is [25].
```

## Declaration `fib_pos`

Axioms used: Quot.sound, propext.

```text
[1] the constant Nat.
[2] the constant LT.lt at universe levels (0).
[3] [2] applied to [1].
[4] the constant instLTNat.
[5] [3] applied to [4].
[6] the constant OfNat.ofNat at universe levels (0).
[7] [6] applied to [1].
[8] the natural number literal 0.
[9] [7] applied to [8].
[10] the constant instOfNatNat.
[11] [10] applied to [8].
[12] [9] applied to [11].
[13] [5] applied to [12].
[14] the variable bound 0 binders out (0 = nearest).
[15] [13] applied to [14].
[16] the constant fib.
[17] the variable bound 1 binders out (0 = nearest).
[18] [16] applied to [17].
[19] [13] applied to [18].
[20] for every explicit argument "x._@.Structures.4194099720._hygCtx._hyg.18" of type [15], the type [19].
[21] for every explicit argument "n" of type [1], the type [20].
The type (statement) of fib_pos is [21].
[22] the constant Nat.brecOn at universe levels (0).
[23] the function of one explicit argument "x._@.Structures.4194099720._hygCtx._hyg.17" of type [1], returning [20].
[24] [22] applied to [23].
[25] [24] applied to [17].
[26] the constant fib_pos._f.
[27] [25] applied to [26].
[28] [27] applied to [14].
[29] the function of one explicit argument "x._@.Structures.4194099720._hygCtx._hyg.18" of type [15], returning [28].
[30] the function of one explicit argument "x._@.Structures.4194099720._hygCtx._hyg.17" of type [1], returning [29].
The value (proof or definition) of fib_pos is [30].
```

## Declaration `arr`

Axioms used: none.

```text
[1] the constant Array at universe levels (0).
[2] the constant Nat.
[3] [1] applied to [2].
[4] the constant LT.lt at universe levels (0).
[5] [4] applied to [2].
[6] the constant instLTNat.
[7] [5] applied to [6].
[8] the variable bound 0 binders out (0 = nearest).
[9] [7] applied to [8].
[10] the constant Array.size at universe levels (0).
[11] [10] applied to [2].
[12] the variable bound 1 binders out (0 = nearest).
[13] [11] applied to [12].
[14] [9] applied to [13].
[15] for every explicit argument "h" of type [14], the type [2].
[16] for every explicit argument "i" of type [2], the type [15].
[17] for every explicit argument "a" of type [3], the type [16].
The type (statement) of arr is [17].
[18] the constant HAdd.hAdd at universe levels (0, 0, 0).
[19] [18] applied to [2].
[20] [19] applied to [2].
[21] [20] applied to [2].
[22] the constant instHAdd at universe levels (0).
[23] [22] applied to [2].
[24] the constant instAddNat.
[25] [23] applied to [24].
[26] [21] applied to [25].
[27] the constant GetElem.getElem at universe levels (0, 0, 0).
[28] [27] applied to [3].
[29] [28] applied to [2].
[30] [29] applied to [2].
[31] the function of one explicit argument "i" of type [2], returning [14].
[32] the function of one explicit argument "xs" of type [3], returning [31].
[33] [30] applied to [32].
[34] the constant Array.instGetElemNatLtSize at universe levels (0).
[35] [34] applied to [2].
[36] [33] applied to [35].
[37] the variable bound 2 binders out (0 = nearest).
[38] [36] applied to [37].
[39] [38] applied to [12].
[40] [39] applied to [8].
[41] [26] applied to [40].
[42] [11] applied to [37].
[43] [41] applied to [42].
[44] the function of one explicit argument "h" of type [14], returning [43].
[45] the function of one explicit argument "i" of type [2], returning [44].
[46] the function of one explicit argument "a" of type [3], returning [45].
The value (proof or definition) of arr is [46].
```

## Declaration `Even'`

Axioms used: none.

```text
[1] the constant Nat.
[2] the universe Sort 0.
[3] for every explicit argument "a._@._internal._hyg.0" of type [1], the type [2].
The type (statement) of Even' is [3].
[4] the constant Exists at universe levels (1).
[5] [4] applied to [1].
[6] the constant Eq at universe levels (1).
[7] [6] applied to [1].
[8] the variable bound 1 binders out (0 = nearest).
[9] [7] applied to [8].
[10] the constant HMul.hMul at universe levels (0, 0, 0).
[11] [10] applied to [1].
[12] [11] applied to [1].
[13] [12] applied to [1].
[14] the constant instHMul at universe levels (0).
[15] [14] applied to [1].
[16] the constant instMulNat.
[17] [15] applied to [16].
[18] [13] applied to [17].
[19] the constant OfNat.ofNat at universe levels (0).
[20] [19] applied to [1].
[21] the natural number literal 2.
[22] [20] applied to [21].
[23] the constant instOfNatNat.
[24] [23] applied to [21].
[25] [22] applied to [24].
[26] [18] applied to [25].
[27] the variable bound 0 binders out (0 = nearest).
[28] [26] applied to [27].
[29] [9] applied to [28].
[30] the function of one explicit argument "k" of type [1], returning [29].
[31] [5] applied to [30].
[32] the function of one explicit argument "n" of type [1], returning [31].
The value (proof or definition) of Even' is [32].
```

## Declaration `ev_all`

Axioms used: Quot.sound, propext.

```text
[1] the constant Nat.
[2] the constant Or.
[3] the constant Eq at universe levels (1).
[4] [3] applied to [1].
[5] the constant HMod.hMod at universe levels (0, 0, 0).
[6] [5] applied to [1].
[7] [6] applied to [1].
[8] [7] applied to [1].
[9] the constant instHMod at universe levels (0).
[10] [9] applied to [1].
[11] the constant Nat.instMod.
[12] [10] applied to [11].
[13] [8] applied to [12].
[14] the variable bound 0 binders out (0 = nearest).
[15] [13] applied to [14].
[16] the constant OfNat.ofNat at universe levels (0).
[17] [16] applied to [1].
[18] the natural number literal 2.
[19] [17] applied to [18].
[20] the constant instOfNatNat.
[21] [20] applied to [18].
[22] [19] applied to [21].
[23] [15] applied to [22].
[24] [4] applied to [23].
[25] the natural number literal 0.
[26] [17] applied to [25].
[27] [20] applied to [25].
[28] [26] applied to [27].
[29] [24] applied to [28].
[30] [2] applied to [29].
[31] the natural number literal 1.
[32] [17] applied to [31].
[33] [20] applied to [31].
[34] [32] applied to [33].
[35] [24] applied to [34].
[36] [30] applied to [35].
[37] for every explicit argument "n" of type [1], the type [36].
The type (statement) of ev_all is [37].
[38] the constant Nat.brecOn at universe levels (0).
[39] the constant And.
[40] [39] applied to [36].
[41] [40] applied to [36].
[42] the function of one explicit argument "t" of type [1], returning [41].
[43] [38] applied to [42].
[44] [43] applied to [14].
[45] the constant Nat.below at universe levels (0).
[46] [45] applied to [42].
[47] [46] applied to [14].
[48] the constant And.intro.
[49] the variable bound 1 binders out (0 = nearest).
[50] [13] applied to [49].
[51] [50] applied to [22].
[52] [4] applied to [51].
[53] [52] applied to [28].
[54] [2] applied to [53].
[55] [52] applied to [34].
[56] [54] applied to [55].
[57] [48] applied to [56].
[58] [57] applied to [56].
[59] the constant ev_all._f.
[60] [59] applied to [49].
[61] [60] applied to [14].
[62] [58] applied to [61].
[63] the constant od_all._f.
[64] [63] applied to [49].
[65] [64] applied to [14].
[66] [62] applied to [65].
[67] the function of one explicit argument "f" of type [47], returning [66].
[68] the function of one explicit argument "t" of type [1], returning [67].
[69] [44] applied to [68].
[70] field number 0 (counting from 0) of the And structure [69].
[71] the function of one explicit argument "x._@.Structures.2477502514._hygCtx._hyg.46" of type [1], returning [70].
The value (proof or definition) of ev_all is [71].
```

## Declaration `cantor`

Axioms used: none.

Universe parameters: u.

```text
[1] the universe Sort (u+1).
[2] the variable bound 0 binders out (0 = nearest).
[3] the variable bound 1 binders out (0 = nearest).
[4] the universe Sort 0.
[5] for every explicit argument "a._@._internal._hyg.0" of type [3], the type [4].
[6] for every explicit argument "a._@._internal._hyg.0" of type [2], the type [5].
[7] the constant Not.
[8] the constant Exists at universe levels ((u+1)).
[9] the variable bound 2 binders out (0 = nearest).
[10] [8] applied to [9].
[11] the constant Eq at universe levels ((u+1)).
[12] the variable bound 3 binders out (0 = nearest).
[13] for every explicit argument "a._@._internal._hyg.0" of type [12], the type [4].
[14] [11] applied to [13].
[15] [9] applied to [2].
[16] [14] applied to [15].
[17] [16] applied to [3].
[18] the function of one explicit argument "a" of type [9], returning [17].
[19] [10] applied to [18].
[20] for every explicit argument "p" of type [5], the type [19].
[21] [7] applied to [20].
[22] for every explicit argument "f" of type [6], the type [21].
[23] for every implicit argument "α" of type [1], the type [22].
The type (statement) of cantor is [23].
[24] the constant Exists.casesOn at universe levels ((u+1)).
[25] [24] applied to [9].
[26] [12] applied to [2].
[27] [26] applied to [2].
[28] [7] applied to [27].
[29] the function of one explicit argument "x" of type [12], returning [28].
[30] [16] applied to [29].
[31] the function of one explicit argument "a" of type [9], returning [30].
[32] [25] applied to [31].
[33] [10] applied to [31].
[34] the constant False.
[35] the function of one explicit argument "x" of type [33], returning [34].
[36] [32] applied to [35].
[37] [15] applied to [2].
[38] [7] applied to [37].
[39] the function of one explicit argument "x" of type [9], returning [38].
[40] [2] applied to [39].
[41] [36] applied to [40].
[42] the constant Iff.
[43] [12] applied to [3].
[44] [43] applied to [3].
[45] [42] applied to [44].
[46] [7] applied to [44].
[47] [45] applied to [46].
[48] the constant Iff.of_eq.
[49] [48] applied to [44].
[50] [49] applied to [46].
[51] the constant congrFun at universe levels ((u+1), 1).
[52] the variable bound 4 binders out (0 = nearest).
[53] [51] applied to [52].
[54] the function of one explicit argument "x" of type [52], returning [4].
[55] [53] applied to [54].
[56] [55] applied to [43].
[57] [52] applied to [2].
[58] [57] applied to [2].
[59] [7] applied to [58].
[60] the function of one explicit argument "x" of type [52], returning [59].
[61] [56] applied to [60].
[62] [61] applied to [2].
[63] [62] applied to [3].
[64] [50] applied to [63].
[65] [52] applied to [9].
[66] [65] applied to [9].
[67] [7] applied to [66].
[68] the constant Iff.mpr.
[69] the variable bound 5 binders out (0 = nearest).
[70] [69] applied to [12].
[71] [70] applied to [12].
[72] [68] applied to [71].
[73] [7] applied to [71].
[74] [72] applied to [73].
[75] [74] applied to [3].
[76] [75] applied to [2].
[77] [2] applied to [76].
[78] the function of one explicit argument "hn" of type [67], returning [77].
[79] the constant Iff.mp.
[80] [79] applied to [71].
[81] [80] applied to [73].
[82] [81] applied to [3].
[83] [82] applied to [2].
[84] [83] applied to [2].
[85] the function of one explicit argument "hp" of type [66], returning [84].
[86] [78] applied to [85].
[87] letting "this" of type [47] be [64], the term [86].
[88] the function of one explicit argument "ha" of type [30], returning [87].
[89] the function of one explicit argument "a" of type [9], returning [88].
[90] [41] applied to [89].
[91] the function of one explicit argument "h" of type [20], returning [90].
[92] the function of one explicit argument "f" of type [6], returning [91].
[93] the function of one implicit argument "α" of type [1], returning [92].
The value (proof or definition) of cantor is [93].
```

## Declaration `even_add`

Axioms used: Quot.sound, propext.

```text
[1] the constant Nat.
[2] the constant Even'.
[3] the variable bound 1 binders out (0 = nearest).
[4] [2] applied to [3].
[5] the constant HAdd.hAdd at universe levels (0, 0, 0).
[6] [5] applied to [1].
[7] [6] applied to [1].
[8] [7] applied to [1].
[9] the constant instHAdd at universe levels (0).
[10] [9] applied to [1].
[11] the constant instAddNat.
[12] [10] applied to [11].
[13] [8] applied to [12].
[14] the variable bound 3 binders out (0 = nearest).
[15] [13] applied to [14].
[16] the variable bound 2 binders out (0 = nearest).
[17] [15] applied to [16].
[18] [2] applied to [17].
[19] for every explicit argument "a._@._internal._hyg.0" of type [4], the type [18].
[20] for every explicit argument "a._@._internal._hyg.0" of type [4], the type [19].
[21] for every implicit argument "b" of type [1], the type [20].
[22] for every implicit argument "a" of type [1], the type [21].
The type (statement) of even_add is [22].
[23] the constant even_add.match_1_1.
[24] [23] applied to [16].
[25] [2] applied to [16].
[26] the variable bound 4 binders out (0 = nearest).
[27] [13] applied to [26].
[28] [27] applied to [14].
[29] [2] applied to [28].
[30] for every explicit argument "a._@._internal._hyg.0" of type [25], the type [29].
[31] the function of one explicit argument "h._@.Structures.1123512779._hygCtx.22.Structures.1123512779._hygCtx._hyg.34" of type [25], returning [30].
[32] [24] applied to [31].
[33] the variable bound 0 binders out (0 = nearest).
[34] [32] applied to [33].
[35] the constant Eq at universe levels (1).
[36] [35] applied to [1].
[37] [36] applied to [14].
[38] the constant HMul.hMul at universe levels (0, 0, 0).
[39] [38] applied to [1].
[40] [39] applied to [1].
[41] [40] applied to [1].
[42] the constant instHMul at universe levels (0).
[43] [42] applied to [1].
[44] the constant instMulNat.
[45] [43] applied to [44].
[46] [41] applied to [45].
[47] the constant OfNat.ofNat at universe levels (0).
[48] [47] applied to [1].
[49] the natural number literal 2.
[50] [48] applied to [49].
[51] the constant instOfNatNat.
[52] [51] applied to [49].
[53] [50] applied to [52].
[54] [46] applied to [53].
[55] [54] applied to [33].
[56] [37] applied to [55].
[57] [2] applied to [14].
[58] [23] applied to [26].
[59] [2] applied to [26].
[60] the variable bound 6 binders out (0 = nearest).
[61] [13] applied to [60].
[62] the variable bound 5 binders out (0 = nearest).
[63] [61] applied to [62].
[64] [2] applied to [63].
[65] the function of one explicit argument "h._@.Structures.1123512779._hygCtx.50.Structures.1123512779._hygCtx._hyg.62" of type [59], returning [64].
[66] [58] applied to [65].
[67] [66] applied to [33].
[68] [36] applied to [62].
[69] [68] applied to [55].
[70] the constant Exists.intro at universe levels (1).
[71] [70] applied to [1].
[72] the variable bound 8 binders out (0 = nearest).
[73] [13] applied to [72].
[74] the variable bound 7 binders out (0 = nearest).
[75] [73] applied to [74].
[76] [36] applied to [75].
[77] [76] applied to [55].
[78] the function of one explicit argument "k" of type [1], returning [77].
[79] [71] applied to [78].
[80] [27] applied to [3].
[81] [79] applied to [80].
[82] the constant Decidable.byContradiction.
[83] [13] applied to [74].
[84] [83] applied to [60].
[85] [36] applied to [84].
[86] [54] applied to [80].
[87] [85] applied to [86].
[88] [82] applied to [87].
[89] the constant instDecidableEqNat.
[90] [89] applied to [84].
[91] [90] applied to [86].
[92] [88] applied to [91].
[93] the constant Not.
[94] [93] applied to [87].
[95] the constant even_add._proof_1_3.
[96] [95] applied to [72].
[97] [96] applied to [74].
[98] [97] applied to [62].
[99] [98] applied to [26].
[100] [99] applied to [16].
[101] [100] applied to [3].
[102] [101] applied to [33].
[103] the function of one explicit argument "a._@._internal.0.Structures.1123512779._hygCtx._hyg.90" of type [94], returning [102].
[104] [92] applied to [103].
[105] [81] applied to [104].
[106] the function of one explicit argument "hy" of type [69], returning [105].
[107] the function of one explicit argument "y" of type [1], returning [106].
[108] [67] applied to [107].
[109] the function of one explicit argument "h._@.Structures.1123512779._hygCtx._hyg.50" of type [57], returning [108].
[110] the function of one explicit argument "hx" of type [56], returning [109].
[111] the function of one explicit argument "x" of type [1], returning [110].
[112] [34] applied to [111].
[113] the function of one explicit argument "h._@.Structures.1123512779._hygCtx._hyg.22" of type [4], returning [112].
[114] the function of one implicit argument "b" of type [1], returning [113].
[115] the function of one implicit argument "a" of type [1], returning [114].
The value (proof or definition) of even_add is [115].
```

## Declaration `lv`

Axioms used: none.

Universe parameters: u, v.

```text
[1] the universe Sort (u+1).
[2] the universe Sort (max(u, v)+1).
[3] the variable bound 1 binders out (0 = nearest).
[4] the constant Eq at universe levels ((u+1)).
[5] the variable bound 3 binders out (0 = nearest).
[6] [4] applied to [5].
[7] the constant Prod.fst at universe levels (u, max(u, v)).
[8] [7] applied to [5].
[9] the variable bound 2 binders out (0 = nearest).
[10] [8] applied to [9].
[11] the constant Prod.mk at universe levels (u, max(u, v)).
[12] [11] applied to [5].
[13] [12] applied to [9].
[14] [13] applied to [3].
[15] the variable bound 0 binders out (0 = nearest).
[16] [14] applied to [15].
[17] [10] applied to [16].
[18] [6] applied to [17].
[19] [18] applied to [3].
[20] for every explicit argument "y" of type [3], the type [19].
[21] for every explicit argument "x" of type [3], the type [20].
[22] for every implicit argument "β" of type [2], the type [21].
[23] for every implicit argument "α" of type [1], the type [22].
The type (statement) of lv is [23].
[24] the constant rfl at universe levels ((u+1)).
[25] [24] applied to [5].
[26] [25] applied to [17].
[27] the function of one explicit argument "y" of type [3], returning [26].
[28] the function of one explicit argument "x" of type [3], returning [27].
[29] the function of one implicit argument "β" of type [2], returning [28].
[30] the function of one implicit argument "α" of type [1], returning [29].
The value (proof or definition) of lv is [30].
```

## Declaration `sigma_ex`

Axioms used: propext.

```text
[1] the constant Sigma at universe levels (0, 0).
[2] the constant Nat.
[3] [1] applied to [2].
[4] the constant Fin.
[5] the constant HAdd.hAdd at universe levels (0, 0, 0).
[6] [5] applied to [2].
[7] [6] applied to [2].
[8] [7] applied to [2].
[9] the constant instHAdd at universe levels (0).
[10] [9] applied to [2].
[11] the constant instAddNat.
[12] [10] applied to [11].
[13] [8] applied to [12].
[14] the variable bound 0 binders out (0 = nearest).
[15] [13] applied to [14].
[16] the constant OfNat.ofNat at universe levels (0).
[17] [16] applied to [2].
[18] the natural number literal 1.
[19] [17] applied to [18].
[20] the constant instOfNatNat.
[21] [20] applied to [18].
[22] [19] applied to [21].
[23] [15] applied to [22].
[24] [4] applied to [23].
[25] the function of one explicit argument "n" of type [2], returning [24].
[26] [3] applied to [25].
The type (statement) of sigma_ex is [26].
[27] the constant Sigma.mk at universe levels (0, 0).
[28] [27] applied to [2].
[29] [28] applied to [25].
[30] the natural number literal 0.
[31] [17] applied to [30].
[32] [20] applied to [30].
[33] [31] applied to [32].
[34] [29] applied to [33].
[35] [13] applied to [33].
[36] [35] applied to [22].
[37] [4] applied to [36].
[38] [16] applied to [37].
[39] [38] applied to [30].
[40] the constant Fin.instOfNat.
[41] [40] applied to [36].
[42] the constant sigma_ex._proof_1.
[43] [41] applied to [42].
[44] [43] applied to [30].
[45] [39] applied to [44].
[46] [34] applied to [45].
The value (proof or definition) of sigma_ex is [46].
```

## Declaration `Pos.double`

Axioms used: Quot.sound, propext.

```text
[1] the constant Pos.
[2] for every explicit argument "p" of type [1], the type [1].
The type (statement) of Pos.double is [2].
[3] the constant Pos.mk.
[4] the constant HMul.hMul at universe levels (0, 0, 0).
[5] the constant Nat.
[6] [4] applied to [5].
[7] [6] applied to [5].
[8] [7] applied to [5].
[9] the constant instHMul at universe levels (0).
[10] [9] applied to [5].
[11] the constant instMulNat.
[12] [10] applied to [11].
[13] [8] applied to [12].
[14] the constant Pos.val.
[15] the variable bound 0 binders out (0 = nearest).
[16] [14] applied to [15].
[17] [13] applied to [16].
[18] the constant OfNat.ofNat at universe levels (0).
[19] [18] applied to [5].
[20] the natural number literal 2.
[21] [19] applied to [20].
[22] the constant instOfNatNat.
[23] [22] applied to [20].
[24] [21] applied to [23].
[25] [17] applied to [24].
[26] [3] applied to [25].
[27] the constant Pos.double._proof_2.
[28] [27] applied to [15].
[29] [26] applied to [28].
[30] the function of one explicit argument "p" of type [1], returning [29].
The value (proof or definition) of Pos.double is [30].
```

## Declaration `words`

Axioms used: Classical.choice, Quot.sound, propext.

```text
[1] the constant String.
[2] the constant Nat.
[3] for every explicit argument "s" of type [1], the type [2].
The type (statement) of words is [3].
[4] the constant String.length.
[5] the variable bound 0 binders out (0 = nearest).
[6] [4] applied to [5].
[7] the function of one explicit argument "s" of type [1], returning [6].
The value (proof or definition) of words is [7].
```

## Declaration `Expr.lit`

Axioms used: none.

```text
[1] the constant Nat.
[2] the constant Expr.
[3] for every explicit argument "n" of type [1], the type [2].
The type (statement) of Expr.lit is [3].
```

## Declaration `Expr.add`

Axioms used: none.

```text
[1] the constant Expr.
[2] for every explicit argument "b" of type [1], the type [1].
[3] for every explicit argument "a" of type [1], the type [2].
The type (statement) of Expr.add is [3].
```

## Declaration `Expr.mul`

Axioms used: none.

```text
[1] the constant Expr.
[2] for every explicit argument "b" of type [1], the type [1].
[3] for every explicit argument "a" of type [1], the type [2].
The type (statement) of Expr.mul is [3].
```

## Declaration `fib._f`

Axioms used: none.

```text
[1] the constant Nat.
[2] the constant Nat.below at universe levels (1).
[3] the function of one explicit argument "x._@.Init.Prelude.427477602._hygCtx._hyg.10" of type [1], returning [1].
[4] [2] applied to [3].
[5] the variable bound 0 binders out (0 = nearest).
[6] [4] applied to [5].
[7] for every explicit argument "f" of type [6], the type [1].
[8] for every explicit argument "x._@.Init.Prelude.427477602._hygCtx._hyg.10" of type [1], the type [7].
The type (statement) of fib._f is [8].
[9] the constant fib.match_1 at universe levels (1).
[10] the function of one explicit argument "x._@.Init.Prelude.427477602._hygCtx.10.Init.Prelude.427477602._hygCtx._hyg.21" of type [1], returning [7].
[11] [9] applied to [10].
[12] the variable bound 1 binders out (0 = nearest).
[13] [11] applied to [12].
[14] the constant Unit.
[15] the constant OfNat.ofNat at universe levels (0).
[16] [15] applied to [1].
[17] the natural number literal 0.
[18] [16] applied to [17].
[19] the constant instOfNatNat.
[20] [19] applied to [17].
[21] [18] applied to [20].
[22] [4] applied to [21].
[23] the function of one explicit argument "x._@.Structures.632112219._hygCtx._hyg.48" of type [22], returning [21].
[24] the function of one explicit argument "_" of type [14], returning [23].
[25] [13] applied to [24].
[26] the natural number literal 1.
[27] [16] applied to [26].
[28] [19] applied to [26].
[29] [27] applied to [28].
[30] [4] applied to [29].
[31] the function of one explicit argument "x._@.Structures.632112219._hygCtx._hyg.48" of type [30], returning [29].
[32] the function of one explicit argument "_" of type [14], returning [31].
[33] [25] applied to [32].
[34] the constant Nat.succ.
[35] [34] applied to [5].
[36] [34] applied to [35].
[37] [4] applied to [36].
[38] the constant HAdd.hAdd at universe levels (0, 0, 0).
[39] [38] applied to [1].
[40] [39] applied to [1].
[41] [40] applied to [1].
[42] the constant instHAdd at universe levels (0).
[43] [42] applied to [1].
[44] the constant instAddNat.
[45] [43] applied to [44].
[46] [41] applied to [45].
[47] field number 1 (counting from 0) of the PProd structure [5].
[48] field number 0 (counting from 0) of the PProd structure [47].
[49] [46] applied to [48].
[50] field number 0 (counting from 0) of the PProd structure [5].
[51] [49] applied to [50].
[52] the function of one explicit argument "x._@.Structures.632112219._hygCtx._hyg.48" of type [37], returning [51].
[53] the function of one explicit argument "n" of type [1], returning [52].
[54] [33] applied to [53].
[55] [54] applied to [5].
[56] the function of one explicit argument "f" of type [6], returning [55].
[57] the function of one explicit argument "x._@.Structures.632112219._hygCtx._hyg.5" of type [1], returning [56].
The value (proof or definition) of fib._f is [57].
```

## Declaration `Pos.mk`

Axioms used: none.

```text
[1] the constant Nat.
[2] the constant GT.gt at universe levels (0).
[3] [2] applied to [1].
[4] the constant instLTNat.
[5] [3] applied to [4].
[6] the variable bound 0 binders out (0 = nearest).
[7] [5] applied to [6].
[8] the constant OfNat.ofNat at universe levels (0).
[9] [8] applied to [1].
[10] the natural number literal 0.
[11] [9] applied to [10].
[12] the constant instOfNatNat.
[13] [12] applied to [10].
[14] [11] applied to [13].
[15] [7] applied to [14].
[16] the constant Pos.
[17] for every explicit argument "pos" of type [15], the type [16].
[18] for every explicit argument "val" of type [1], the type [17].
The type (statement) of Pos.mk is [18].
```

## Declaration `sumTo.go._f`

Axioms used: none.

```text
[1] the constant Nat.
[2] the constant Nat.below at universe levels (1).
[3] for every explicit argument "n" of type [1], the type [1].
[4] the function of one explicit argument "x._@.Init.Prelude.2314059840._hygCtx._hyg.14" of type [1], returning [3].
[5] [2] applied to [4].
[6] the variable bound 0 binders out (0 = nearest).
[7] [5] applied to [6].
[8] for every explicit argument "f" of type [7], the type [3].
[9] for every explicit argument "x._@.Init.Prelude.2314059840._hygCtx._hyg.14" of type [1], the type [8].
The type (statement) of sumTo.go._f is [9].
[10] the constant sumTo.go.match_1 at universe levels (1).
[11] the variable bound 1 binders out (0 = nearest).
[12] [5] applied to [11].
[13] for every explicit argument "x._@.Structures.2799588780._hygCtx._hyg.66" of type [12], the type [1].
[14] the function of one explicit argument "x._@.Structures.2799588780._hygCtx.11.Structures.2799588780._hygCtx._hyg.32" of type [1], returning [13].
[15] the function of one explicit argument "x._@.Structures.2799588780._hygCtx.10.Structures.2799588780._hygCtx._hyg.29" of type [1], returning [14].
[16] [10] applied to [15].
[17] the variable bound 2 binders out (0 = nearest).
[18] [16] applied to [17].
[19] [18] applied to [6].
[20] the constant OfNat.ofNat at universe levels (0).
[21] [20] applied to [1].
[22] the natural number literal 0.
[23] [21] applied to [22].
[24] the constant instOfNatNat.
[25] [24] applied to [22].
[26] [23] applied to [25].
[27] [5] applied to [26].
[28] the function of one explicit argument "x._@.Init.Prelude.462884191._hygCtx._hyg.60" of type [27], returning [11].
[29] the function of one explicit argument "a" of type [1], returning [28].
[30] [19] applied to [29].
[31] the constant Nat.succ.
[32] [31] applied to [11].
[33] [5] applied to [32].
[34] field number 0 (counting from 0) of the PProd structure [6].
[35] the constant HAdd.hAdd at universe levels (0, 0, 0).
[36] [35] applied to [1].
[37] [36] applied to [1].
[38] [37] applied to [1].
[39] the constant instHAdd at universe levels (0).
[40] [39] applied to [1].
[41] the constant instAddNat.
[42] [40] applied to [41].
[43] [38] applied to [42].
[44] [43] applied to [11].
[45] [44] applied to [17].
[46] [43] applied to [45].
[47] the natural number literal 1.
[48] [21] applied to [47].
[49] [24] applied to [47].
[50] [48] applied to [49].
[51] [46] applied to [50].
[52] [34] applied to [51].
[53] the function of one explicit argument "x._@.Structures.2799588780._hygCtx._hyg.66" of type [33], returning [52].
[54] the function of one explicit argument "acc" of type [1], returning [53].
[55] the function of one explicit argument "k" of type [1], returning [54].
[56] [30] applied to [55].
[57] [56] applied to [11].
[58] the function of one explicit argument "a._@._internal._hyg.0" of type [1], returning [57].
[59] the function of one explicit argument "f" of type [7], returning [58].
[60] the function of one explicit argument "a._@._internal._hyg.0" of type [1], returning [59].
The value (proof or definition) of sumTo.go._f is [60].
```

## Declaration `Expr.eval._f`

Axioms used: none.

```text
[1] the constant Expr.
[2] the constant Expr.below at universe levels (1).
[3] the constant Nat.
[4] the function of one explicit argument "x._@.Structures.4028165292._hygCtx._hyg.5" of type [1], returning [3].
[5] [2] applied to [4].
[6] the variable bound 0 binders out (0 = nearest).
[7] [5] applied to [6].
[8] for every explicit argument "f" of type [7], the type [3].
[9] for every explicit argument "x._@.Structures.4028165292._hygCtx._hyg.5" of type [1], the type [8].
The type (statement) of Expr.eval._f is [9].
[10] the constant Expr.eval.match_1 at universe levels (1).
[11] the function of one explicit argument "x._@.Structures.4028165292._hygCtx.5.Structures.4028165292._hygCtx._hyg.16" of type [1], returning [8].
[12] [10] applied to [11].
[13] the variable bound 1 binders out (0 = nearest).
[14] [12] applied to [13].
[15] the constant Expr.lit.
[16] [15] applied to [6].
[17] [5] applied to [16].
[18] the function of one explicit argument "x._@.Structures.4028165292._hygCtx._hyg.52" of type [17], returning [13].
[19] the function of one explicit argument "n" of type [3], returning [18].
[20] [14] applied to [19].
[21] the constant Expr.add.
[22] [21] applied to [13].
[23] [22] applied to [6].
[24] [5] applied to [23].
[25] the constant HAdd.hAdd at universe levels (0, 0, 0).
[26] [25] applied to [3].
[27] [26] applied to [3].
[28] [27] applied to [3].
[29] the constant instHAdd at universe levels (0).
[30] [29] applied to [3].
[31] the constant instAddNat.
[32] [30] applied to [31].
[33] [28] applied to [32].
[34] field number 0 (counting from 0) of the PProd structure [6].
[35] field number 0 (counting from 0) of the PProd structure [34].
[36] [33] applied to [35].
[37] field number 1 (counting from 0) of the PProd structure [6].
[38] field number 0 (counting from 0) of the PProd structure [37].
[39] [36] applied to [38].
[40] the function of one explicit argument "x._@.Structures.4028165292._hygCtx._hyg.52" of type [24], returning [39].
[41] the function of one explicit argument "b" of type [1], returning [40].
[42] the function of one explicit argument "a" of type [1], returning [41].
[43] [20] applied to [42].
[44] the constant Expr.mul.
[45] [44] applied to [13].
[46] [45] applied to [6].
[47] [5] applied to [46].
[48] the constant HMul.hMul at universe levels (0, 0, 0).
[49] [48] applied to [3].
[50] [49] applied to [3].
[51] [50] applied to [3].
[52] the constant instHMul at universe levels (0).
[53] [52] applied to [3].
[54] the constant instMulNat.
[55] [53] applied to [54].
[56] [51] applied to [55].
[57] [56] applied to [35].
[58] [57] applied to [38].
[59] the function of one explicit argument "x._@.Structures.4028165292._hygCtx._hyg.52" of type [47], returning [58].
[60] the function of one explicit argument "b" of type [1], returning [59].
[61] the function of one explicit argument "a" of type [1], returning [60].
[62] [43] applied to [61].
[63] [62] applied to [6].
[64] the function of one explicit argument "f" of type [7], returning [63].
[65] the function of one explicit argument "x._@.Structures.4028165292._hygCtx._hyg.5" of type [1], returning [64].
The value (proof or definition) of Expr.eval._f is [65].
```

## Declaration `Expr.swap._f`

Axioms used: none.

```text
[1] the constant Expr.
[2] the constant Expr.below at universe levels (1).
[3] the function of one explicit argument "x._@.Structures.2605673588._hygCtx._hyg.5" of type [1], returning [1].
[4] [2] applied to [3].
[5] the variable bound 0 binders out (0 = nearest).
[6] [4] applied to [5].
[7] for every explicit argument "f" of type [6], the type [1].
[8] for every explicit argument "x._@.Structures.2605673588._hygCtx._hyg.5" of type [1], the type [7].
The type (statement) of Expr.swap._f is [8].
[9] the constant Expr.eval.match_1 at universe levels (1).
[10] the function of one explicit argument "x._@.Structures.2605673588._hygCtx.5.Structures.2605673588._hygCtx._hyg.16" of type [1], returning [7].
[11] [9] applied to [10].
[12] the variable bound 1 binders out (0 = nearest).
[13] [11] applied to [12].
[14] the constant Nat.
[15] the constant Expr.lit.
[16] [15] applied to [5].
[17] [4] applied to [16].
[18] [15] applied to [12].
[19] the function of one explicit argument "x._@.Structures.2605673588._hygCtx._hyg.49" of type [17], returning [18].
[20] the function of one explicit argument "n" of type [14], returning [19].
[21] [13] applied to [20].
[22] the constant Expr.add.
[23] [22] applied to [12].
[24] [23] applied to [5].
[25] [4] applied to [24].
[26] field number 1 (counting from 0) of the PProd structure [5].
[27] field number 0 (counting from 0) of the PProd structure [26].
[28] [22] applied to [27].
[29] field number 0 (counting from 0) of the PProd structure [5].
[30] field number 0 (counting from 0) of the PProd structure [29].
[31] [28] applied to [30].
[32] the function of one explicit argument "x._@.Structures.2605673588._hygCtx._hyg.49" of type [25], returning [31].
[33] the function of one explicit argument "b" of type [1], returning [32].
[34] the function of one explicit argument "a" of type [1], returning [33].
[35] [21] applied to [34].
[36] the constant Expr.mul.
[37] [36] applied to [12].
[38] [37] applied to [5].
[39] [4] applied to [38].
[40] [36] applied to [27].
[41] [40] applied to [30].
[42] the function of one explicit argument "x._@.Structures.2605673588._hygCtx._hyg.49" of type [39], returning [41].
[43] the function of one explicit argument "b" of type [1], returning [42].
[44] the function of one explicit argument "a" of type [1], returning [43].
[45] [35] applied to [44].
[46] [45] applied to [5].
[47] the function of one explicit argument "f" of type [6], returning [46].
[48] the function of one explicit argument "x._@.Structures.2605673588._hygCtx._hyg.5" of type [1], returning [47].
The value (proof or definition) of Expr.swap._f is [48].
```

## Declaration `od_all._f`

Axioms used: Quot.sound, propext.

```text
[1] the constant Nat.
[2] the constant Nat.below at universe levels (0).
[3] the constant And.
[4] the constant Or.
[5] the constant Eq at universe levels (1).
[6] [5] applied to [1].
[7] the constant HMod.hMod at universe levels (0, 0, 0).
[8] [7] applied to [1].
[9] [8] applied to [1].
[10] [9] applied to [1].
[11] the constant instHMod at universe levels (0).
[12] [11] applied to [1].
[13] the constant Nat.instMod.
[14] [12] applied to [13].
[15] [10] applied to [14].
[16] the variable bound 0 binders out (0 = nearest).
[17] [15] applied to [16].
[18] the constant OfNat.ofNat at universe levels (0).
[19] [18] applied to [1].
[20] the natural number literal 2.
[21] [19] applied to [20].
[22] the constant instOfNatNat.
[23] [22] applied to [20].
[24] [21] applied to [23].
[25] [17] applied to [24].
[26] [6] applied to [25].
[27] the natural number literal 0.
[28] [19] applied to [27].
[29] [22] applied to [27].
[30] [28] applied to [29].
[31] [26] applied to [30].
[32] [4] applied to [31].
[33] the natural number literal 1.
[34] [19] applied to [33].
[35] [22] applied to [33].
[36] [34] applied to [35].
[37] [26] applied to [36].
[38] [32] applied to [37].
[39] [3] applied to [38].
[40] [39] applied to [38].
[41] the function of one explicit argument "t" of type [1], returning [40].
[42] [2] applied to [41].
[43] [42] applied to [16].
[44] the variable bound 1 binders out (0 = nearest).
[45] [15] applied to [44].
[46] [45] applied to [24].
[47] [6] applied to [46].
[48] [47] applied to [30].
[49] [4] applied to [48].
[50] [47] applied to [36].
[51] [49] applied to [50].
[52] for every explicit argument "f" of type [43], the type [51].
[53] for every explicit argument "x._@.Structures.2477502514._hygCtx._hyg.46" of type [1], the type [52].
The type (statement) of od_all._f is [53].
[54] the constant ev_all.match_1.
[55] the function of one explicit argument "x._@.Structures.2477502514._hygCtx.46.Structures.2477502514._hygCtx._hyg.57" of type [1], returning [52].
[56] [54] applied to [55].
[57] [56] applied to [44].
[58] the constant Unit.
[59] [42] applied to [30].
[60] the constant Or.inl.
[61] [15] applied to [30].
[62] [61] applied to [24].
[63] [6] applied to [62].
[64] [63] applied to [30].
[65] [60] applied to [64].
[66] [63] applied to [36].
[67] [65] applied to [66].
[68] the constant rfl at universe levels (1).
[69] [68] applied to [1].
[70] [69] applied to [62].
[71] [67] applied to [70].
[72] the function of one explicit argument "x._@.Structures.2477502514._hygCtx._hyg.160" of type [59], returning [71].
[73] the function of one explicit argument "_" of type [58], returning [72].
[74] [57] applied to [73].
[75] the constant Nat.succ.
[76] [75] applied to [16].
[77] [42] applied to [76].
[78] the constant Or.elim.
[79] [78] applied to [48].
[80] [79] applied to [50].
[81] the constant HAdd.hAdd at universe levels (0, 0, 0).
[82] [81] applied to [1].
[83] [82] applied to [1].
[84] [83] applied to [1].
[85] the constant instHAdd at universe levels (0).
[86] [85] applied to [1].
[87] the constant instAddNat.
[88] [86] applied to [87].
[89] [84] applied to [88].
[90] [89] applied to [44].
[91] [90] applied to [36].
[92] [15] applied to [91].
[93] [92] applied to [24].
[94] [6] applied to [93].
[95] [94] applied to [30].
[96] [4] applied to [95].
[97] [94] applied to [36].
[98] [96] applied to [97].
[99] [80] applied to [98].
[100] field number 0 (counting from 0) of the PProd structure [16].
[101] field number 0 (counting from 0) of the And structure [100].
[102] [99] applied to [101].
[103] the constant Or.inr.
[104] the variable bound 2 binders out (0 = nearest).
[105] [89] applied to [104].
[106] [105] applied to [36].
[107] [15] applied to [106].
[108] [107] applied to [24].
[109] [6] applied to [108].
[110] [109] applied to [30].
[111] [103] applied to [110].
[112] [109] applied to [36].
[113] [111] applied to [112].
[114] the constant Decidable.byContradiction.
[115] [114] applied to [112].
[116] the constant instDecidableEqNat.
[117] [116] applied to [108].
[118] [117] applied to [36].
[119] [115] applied to [118].
[120] the constant Not.
[121] [120] applied to [112].
[122] the constant ev_all._proof_3.
[123] the variable bound 3 binders out (0 = nearest).
[124] [122] applied to [123].
[125] [124] applied to [44].
[126] [125] applied to [16].
[127] the function of one explicit argument "a._@._internal.0.Structures.2477502514._hygCtx._hyg.98" of type [121], returning [126].
[128] [119] applied to [127].
[129] [113] applied to [128].
[130] the function of one explicit argument "h" of type [48], returning [129].
[131] [102] applied to [130].
[132] [60] applied to [110].
[133] [132] applied to [112].
[134] [114] applied to [110].
[135] [117] applied to [30].
[136] [134] applied to [135].
[137] [120] applied to [110].
[138] the constant ev_all._proof_4.
[139] [138] applied to [123].
[140] [139] applied to [44].
[141] [140] applied to [16].
[142] the function of one explicit argument "a._@._internal.0.Structures.2477502514._hygCtx._hyg.102" of type [137], returning [141].
[143] [136] applied to [142].
[144] [133] applied to [143].
[145] the function of one explicit argument "h" of type [50], returning [144].
[146] [131] applied to [145].
[147] the function of one explicit argument "x._@.Structures.2477502514._hygCtx._hyg.163" of type [77], returning [146].
[148] the function of one explicit argument "n" of type [1], returning [147].
[149] [74] applied to [148].
[150] [149] applied to [16].
[151] the function of one explicit argument "f" of type [43], returning [150].
[152] the function of one explicit argument "x._@.Structures.2477502514._hygCtx._hyg.103" of type [1], returning [151].
The value (proof or definition) of od_all._f is [152].
```

## Declaration `ev_all._f`

Axioms used: Quot.sound, propext.

```text
[1] the constant Nat.
[2] the constant Nat.below at universe levels (0).
[3] the constant And.
[4] the constant Or.
[5] the constant Eq at universe levels (1).
[6] [5] applied to [1].
[7] the constant HMod.hMod at universe levels (0, 0, 0).
[8] [7] applied to [1].
[9] [8] applied to [1].
[10] [9] applied to [1].
[11] the constant instHMod at universe levels (0).
[12] [11] applied to [1].
[13] the constant Nat.instMod.
[14] [12] applied to [13].
[15] [10] applied to [14].
[16] the variable bound 0 binders out (0 = nearest).
[17] [15] applied to [16].
[18] the constant OfNat.ofNat at universe levels (0).
[19] [18] applied to [1].
[20] the natural number literal 2.
[21] [19] applied to [20].
[22] the constant instOfNatNat.
[23] [22] applied to [20].
[24] [21] applied to [23].
[25] [17] applied to [24].
[26] [6] applied to [25].
[27] the natural number literal 0.
[28] [19] applied to [27].
[29] [22] applied to [27].
[30] [28] applied to [29].
[31] [26] applied to [30].
[32] [4] applied to [31].
[33] the natural number literal 1.
[34] [19] applied to [33].
[35] [22] applied to [33].
[36] [34] applied to [35].
[37] [26] applied to [36].
[38] [32] applied to [37].
[39] [3] applied to [38].
[40] [39] applied to [38].
[41] the function of one explicit argument "t" of type [1], returning [40].
[42] [2] applied to [41].
[43] [42] applied to [16].
[44] the variable bound 1 binders out (0 = nearest).
[45] [15] applied to [44].
[46] [45] applied to [24].
[47] [6] applied to [46].
[48] [47] applied to [30].
[49] [4] applied to [48].
[50] [47] applied to [36].
[51] [49] applied to [50].
[52] for every explicit argument "f" of type [43], the type [51].
[53] for every explicit argument "x._@.Structures.2477502514._hygCtx._hyg.46" of type [1], the type [52].
The type (statement) of ev_all._f is [53].
[54] the constant ev_all.match_1.
[55] the function of one explicit argument "x._@.Structures.2477502514._hygCtx.46.Structures.2477502514._hygCtx._hyg.57" of type [1], returning [52].
[56] [54] applied to [55].
[57] [56] applied to [44].
[58] the constant Unit.
[59] [42] applied to [30].
[60] the constant Or.inl.
[61] [15] applied to [30].
[62] [61] applied to [24].
[63] [6] applied to [62].
[64] [63] applied to [30].
[65] [60] applied to [64].
[66] [63] applied to [36].
[67] [65] applied to [66].
[68] the constant rfl at universe levels (1).
[69] [68] applied to [1].
[70] [69] applied to [62].
[71] [67] applied to [70].
[72] the function of one explicit argument "x._@.Structures.2477502514._hygCtx._hyg.160" of type [59], returning [71].
[73] the function of one explicit argument "_" of type [58], returning [72].
[74] [57] applied to [73].
[75] the constant Nat.succ.
[76] [75] applied to [16].
[77] [42] applied to [76].
[78] the constant Or.elim.
[79] [78] applied to [48].
[80] [79] applied to [50].
[81] the constant HAdd.hAdd at universe levels (0, 0, 0).
[82] [81] applied to [1].
[83] [82] applied to [1].
[84] [83] applied to [1].
[85] the constant instHAdd at universe levels (0).
[86] [85] applied to [1].
[87] the constant instAddNat.
[88] [86] applied to [87].
[89] [84] applied to [88].
[90] [89] applied to [44].
[91] [90] applied to [36].
[92] [15] applied to [91].
[93] [92] applied to [24].
[94] [6] applied to [93].
[95] [94] applied to [30].
[96] [4] applied to [95].
[97] [94] applied to [36].
[98] [96] applied to [97].
[99] [80] applied to [98].
[100] field number 0 (counting from 0) of the PProd structure [16].
[101] field number 1 (counting from 0) of the And structure [100].
[102] [99] applied to [101].
[103] the constant Or.inr.
[104] the variable bound 2 binders out (0 = nearest).
[105] [89] applied to [104].
[106] [105] applied to [36].
[107] [15] applied to [106].
[108] [107] applied to [24].
[109] [6] applied to [108].
[110] [109] applied to [30].
[111] [103] applied to [110].
[112] [109] applied to [36].
[113] [111] applied to [112].
[114] the constant Decidable.byContradiction.
[115] [114] applied to [112].
[116] the constant instDecidableEqNat.
[117] [116] applied to [108].
[118] [117] applied to [36].
[119] [115] applied to [118].
[120] the constant Not.
[121] [120] applied to [112].
[122] the constant ev_all._proof_3.
[123] the variable bound 3 binders out (0 = nearest).
[124] [122] applied to [123].
[125] [124] applied to [44].
[126] [125] applied to [16].
[127] the function of one explicit argument "a._@._internal.0.Structures.2477502514._hygCtx._hyg.98" of type [121], returning [126].
[128] [119] applied to [127].
[129] [113] applied to [128].
[130] the function of one explicit argument "h" of type [48], returning [129].
[131] [102] applied to [130].
[132] [60] applied to [110].
[133] [132] applied to [112].
[134] [114] applied to [110].
[135] [117] applied to [30].
[136] [134] applied to [135].
[137] [120] applied to [110].
[138] the constant ev_all._proof_4.
[139] [138] applied to [123].
[140] [139] applied to [44].
[141] [140] applied to [16].
[142] the function of one explicit argument "a._@._internal.0.Structures.2477502514._hygCtx._hyg.102" of type [137], returning [141].
[143] [136] applied to [142].
[144] [133] applied to [143].
[145] the function of one explicit argument "h" of type [50], returning [144].
[146] [131] applied to [145].
[147] the function of one explicit argument "x._@.Structures.2477502514._hygCtx._hyg.160" of type [77], returning [146].
[148] the function of one explicit argument "n" of type [1], returning [147].
[149] [74] applied to [148].
[150] [149] applied to [16].
[151] the function of one explicit argument "f" of type [43], returning [150].
[152] the function of one explicit argument "x._@.Structures.2477502514._hygCtx._hyg.46" of type [1], returning [151].
The value (proof or definition) of ev_all._f is [152].
```

## Declaration `Group'.mk`

Axioms used: none.

Universe parameters: u.

```text
[1] the universe Sort (u+1).
[2] the variable bound 0 binders out (0 = nearest).
[3] the variable bound 1 binders out (0 = nearest).
[4] the variable bound 2 binders out (0 = nearest).
[5] for every explicit argument "a._@._internal._hyg.0" of type [3], the type [4].
[6] for every explicit argument "a._@._internal._hyg.0" of type [2], the type [5].
[7] the variable bound 3 binders out (0 = nearest).
[8] for every explicit argument "a._@._internal._hyg.0" of type [4], the type [7].
[9] the variable bound 4 binders out (0 = nearest).
[10] the variable bound 5 binders out (0 = nearest).
[11] the constant Eq at universe levels ((u+1)).
[12] the variable bound 6 binders out (0 = nearest).
[13] [11] applied to [12].
[14] [10] applied to [4].
[15] [14] applied to [3].
[16] [10] applied to [15].
[17] [16] applied to [2].
[18] [13] applied to [17].
[19] [10] applied to [3].
[20] [19] applied to [2].
[21] [14] applied to [20].
[22] [18] applied to [21].
[23] for every explicit argument "c" of type [10], the type [22].
[24] for every explicit argument "b" of type [9], the type [23].
[25] for every explicit argument "a" of type [7], the type [24].
[26] [11] applied to [10].
[27] [9] applied to [7].
[28] [27] applied to [2].
[29] [26] applied to [28].
[30] [29] applied to [2].
[31] for every explicit argument "a" of type [9], the type [30].
[32] [7] applied to [2].
[33] [10] applied to [32].
[34] [33] applied to [2].
[35] [13] applied to [34].
[36] [35] applied to [9].
[37] for every explicit argument "a" of type [10], the type [36].
[38] the constant Group' at universe levels (u).
[39] [38] applied to [12].
[40] for every explicit argument "inv_mul" of type [37], the type [39].
[41] for every explicit argument "one_mul" of type [31], the type [40].
[42] for every explicit argument "mul_assoc" of type [25], the type [41].
[43] for every explicit argument "inv" of type [8], the type [42].
[44] for every explicit argument "one" of type [3], the type [43].
[45] for every explicit argument "mul" of type [6], the type [44].
[46] for every implicit argument "G" of type [1], the type [45].
The type (statement) of Group'.mk is [46].
```

## Declaration `fib_pos._f`

Axioms used: Quot.sound, propext.

```text
[1] the constant Nat.
[2] the constant Nat.below at universe levels (0).
[3] the constant LT.lt at universe levels (0).
[4] [3] applied to [1].
[5] the constant instLTNat.
[6] [4] applied to [5].
[7] the constant OfNat.ofNat at universe levels (0).
[8] [7] applied to [1].
[9] the natural number literal 0.
[10] [8] applied to [9].
[11] the constant instOfNatNat.
[12] [11] applied to [9].
[13] [10] applied to [12].
[14] [6] applied to [13].
[15] the variable bound 0 binders out (0 = nearest).
[16] [14] applied to [15].
[17] the constant fib.
[18] the variable bound 1 binders out (0 = nearest).
[19] [17] applied to [18].
[20] [14] applied to [19].
[21] for every explicit argument "x._@.Structures.4194099720._hygCtx._hyg.18" of type [16], the type [20].
[22] the function of one explicit argument "x._@.Structures.4194099720._hygCtx._hyg.17" of type [1], returning [21].
[23] [2] applied to [22].
[24] [23] applied to [15].
[25] [14] applied to [18].
[26] the variable bound 2 binders out (0 = nearest).
[27] [17] applied to [26].
[28] [14] applied to [27].
[29] for every explicit argument "x._@.Structures.4194099720._hygCtx._hyg.18" of type [25], the type [28].
[30] for every explicit argument "f" of type [24], the type [29].
[31] for every explicit argument "x._@.Structures.4194099720._hygCtx._hyg.17" of type [1], the type [30].
The type (statement) of fib_pos._f is [31].
[32] the constant fib_pos.match_1_1.
[33] [23] applied to [18].
[34] for every explicit argument "x._@.Structures.4194099720._hygCtx._hyg.114" of type [33], the type [28].
[35] the function of one explicit argument "x._@.Structures.4194099720._hygCtx.18.Structures.4194099720._hygCtx._hyg.39" of type [16], returning [34].
[36] the function of one explicit argument "x._@.Structures.4194099720._hygCtx.17.Structures.4194099720._hygCtx._hyg.36" of type [1], returning [35].
[37] [32] applied to [36].
[38] [37] applied to [26].
[39] [38] applied to [15].
[40] the natural number literal 1.
[41] [8] applied to [40].
[42] [11] applied to [40].
[43] [41] applied to [42].
[44] [14] applied to [43].
[45] [23] applied to [43].
[46] the constant of_decide_eq_true.
[47] [17] applied to [43].
[48] [14] applied to [47].
[49] [46] applied to [48].
[50] the constant Nat.decLt.
[51] [50] applied to [13].
[52] [51] applied to [47].
[53] [49] applied to [52].
[54] the constant id at universe levels (0).
[55] the constant Eq at universe levels (1).
[56] the constant Bool.
[57] [55] applied to [56].
[58] the constant Decidable.decide.
[59] [58] applied to [48].
[60] [59] applied to [52].
[61] [57] applied to [60].
[62] the constant Bool.true.
[63] [61] applied to [62].
[64] [54] applied to [63].
[65] the constant Eq.refl at universe levels (1).
[66] [65] applied to [56].
[67] [66] applied to [62].
[68] [64] applied to [67].
[69] [53] applied to [68].
[70] the function of one explicit argument "x._@.Structures.4194099720._hygCtx._hyg.114" of type [45], returning [69].
[71] the function of one explicit argument "x._@.Structures.4194099720._hygCtx._hyg.46" of type [44], returning [70].
[72] [39] applied to [71].
[73] the constant HAdd.hAdd at universe levels (0, 0, 0).
[74] [73] applied to [1].
[75] [74] applied to [1].
[76] [75] applied to [1].
[77] the constant instHAdd at universe levels (0).
[78] [77] applied to [1].
[79] the constant instAddNat.
[80] [78] applied to [79].
[81] [76] applied to [80].
[82] [81] applied to [15].
[83] the natural number literal 2.
[84] [8] applied to [83].
[85] [11] applied to [83].
[86] [84] applied to [85].
[87] [82] applied to [86].
[88] [14] applied to [87].
[89] the constant Nat.succ.
[90] [89] applied to [18].
[91] [89] applied to [90].
[92] [23] applied to [91].
[93] [81] applied to [26].
[94] [93] applied to [43].
[95] [17] applied to [94].
[96] [14] applied to [95].
[97] field number 0 (counting from 0) of the PProd structure [15].
[98] the constant Decidable.byContradiction.
[99] [14] applied to [94].
[100] [98] applied to [99].
[101] [51] applied to [94].
[102] [100] applied to [101].
[103] the constant Not.
[104] [103] applied to [99].
[105] the constant fib_pos._proof_1_3.
[106] the variable bound 3 binders out (0 = nearest).
[107] [105] applied to [106].
[108] [107] applied to [15].
[109] the function of one explicit argument "a._@._internal.0.Structures.4194099720._hygCtx._hyg.101" of type [104], returning [108].
[110] [102] applied to [109].
[111] [97] applied to [110].
[112] the constant Eq.mpr at universe levels (0).
[113] [81] applied to [106].
[114] [113] applied to [86].
[115] [17] applied to [114].
[116] [14] applied to [115].
[117] [112] applied to [116].
[118] [17] applied to [106].
[119] [81] applied to [118].
[120] [113] applied to [43].
[121] [17] applied to [120].
[122] [119] applied to [121].
[123] [14] applied to [122].
[124] [117] applied to [123].
[125] the universe Sort 0.
[126] [55] applied to [125].
[127] [126] applied to [116].
[128] [127] applied to [123].
[129] [54] applied to [128].
[130] the constant gt_iff_lt._simp_1 at universe levels (0).
[131] [130] applied to [1].
[132] [131] applied to [5].
[133] [132] applied to [122].
[134] [133] applied to [13].
[135] [129] applied to [134].
[136] [124] applied to [135].
[137] [98] applied to [123].
[138] [51] applied to [122].
[139] [137] applied to [138].
[140] [103] applied to [123].
[141] the constant fib_pos._proof_1_8.
[142] the variable bound 4 binders out (0 = nearest).
[143] [141] applied to [142].
[144] [143] applied to [18].
[145] [144] applied to [15].
[146] the function of one explicit argument "a._@._internal.0.Structures.4194099720._hygCtx._hyg.105" of type [140], returning [145].
[147] [139] applied to [146].
[148] [136] applied to [147].
[149] letting "this" of type [96] be [111], the term [148].
[150] the function of one explicit argument "x._@.Structures.4194099720._hygCtx._hyg.114" of type [92], returning [149].
[151] the function of one explicit argument "x._@.Structures.4194099720._hygCtx._hyg.59" of type [88], returning [150].
[152] the function of one explicit argument "n" of type [1], returning [151].
[153] [72] applied to [152].
[154] [153] applied to [18].
[155] the function of one explicit argument "x._@.Structures.4194099720._hygCtx._hyg.18" of type [25], returning [154].
[156] the function of one explicit argument "f" of type [24], returning [155].
[157] the function of one explicit argument "x._@.Structures.4194099720._hygCtx._hyg.17" of type [1], returning [156].
The value (proof or definition) of fib_pos._f is [157].
```

## Declaration `even_add._proof_1_3`

Axioms used: Quot.sound, propext.

```text
[1] the constant Nat.
[2] the constant Eq at universe levels (1).
[3] [2] applied to [1].
[4] the variable bound 2 binders out (0 = nearest).
[5] [3] applied to [4].
[6] the constant HMul.hMul at universe levels (0, 0, 0).
[7] [6] applied to [1].
[8] [7] applied to [1].
[9] [8] applied to [1].
[10] the constant instHMul at universe levels (0).
[11] [10] applied to [1].
[12] the constant instMulNat.
[13] [11] applied to [12].
[14] [9] applied to [13].
[15] the constant OfNat.ofNat at universe levels (0).
[16] [15] applied to [1].
[17] the natural number literal 2.
[18] [16] applied to [17].
[19] the constant instOfNatNat.
[20] [19] applied to [17].
[21] [18] applied to [20].
[22] [14] applied to [21].
[23] the variable bound 0 binders out (0 = nearest).
[24] [22] applied to [23].
[25] [5] applied to [24].
[26] the variable bound 3 binders out (0 = nearest).
[27] [3] applied to [26].
[28] [27] applied to [24].
[29] the constant Not.
[30] the constant HAdd.hAdd at universe levels (0, 0, 0).
[31] [30] applied to [1].
[32] [31] applied to [1].
[33] [32] applied to [1].
[34] the constant instHAdd at universe levels (0).
[35] [34] applied to [1].
[36] the constant instAddNat.
[37] [35] applied to [36].
[38] [33] applied to [37].
[39] the variable bound 5 binders out (0 = nearest).
[40] [38] applied to [39].
[41] the variable bound 4 binders out (0 = nearest).
[42] [40] applied to [41].
[43] [3] applied to [42].
[44] [38] applied to [26].
[45] the variable bound 1 binders out (0 = nearest).
[46] [44] applied to [45].
[47] [22] applied to [46].
[48] [43] applied to [47].
[49] [29] applied to [48].
[50] the constant False.
[51] for every explicit argument "a._@._internal.0.Structures.1123512779._hygCtx._hyg.90" of type [49], the type [50].
[52] for every explicit argument "hy" of type [28], the type [51].
[53] for every explicit argument "y" of type [1], the type [52].
[54] for every explicit argument "hx" of type [25], the type [53].
[55] for every explicit argument "x" of type [1], the type [54].
[56] for every implicit argument "b" of type [1], the type [55].
[57] for every implicit argument "a" of type [1], the type [56].
The type (statement) of even_add._proof_1_3 is [57].
[58] the constant Or.elim.
[59] the constant LT.lt at universe levels (0).
[60] [59] applied to [1].
[61] the constant instLTNat.
[62] [60] applied to [61].
[63] the variable bound 6 binders out (0 = nearest).
[64] [38] applied to [63].
[65] [64] applied to [39].
[66] [62] applied to [65].
[67] [38] applied to [41].
[68] [67] applied to [4].
[69] [22] applied to [68].
[70] [66] applied to [69].
[71] [58] applied to [70].
[72] the constant GT.gt at universe levels (0).
[73] [72] applied to [1].
[74] [73] applied to [61].
[75] [74] applied to [65].
[76] [75] applied to [69].
[77] [71] applied to [76].
[78] [77] applied to [50].
[79] the constant Nat.lt_or_gt_of_ne.
[80] [79] applied to [65].
[81] [80] applied to [69].
[82] [81] applied to [23].
[83] [78] applied to [82].
[84] the constant Lean.Omega.Constraint.not_sat'_of_isImpossible.
[85] the constant Lean.Omega.Constraint.mk.
[86] the constant Option.some at universe levels (0).
[87] the constant Int.
[88] [86] applied to [87].
[89] [15] applied to [87].
[90] the natural number literal 1.
[91] [89] applied to [90].
[92] the constant instOfNat.
[93] [92] applied to [90].
[94] [91] applied to [93].
[95] [88] applied to [94].
[96] [85] applied to [95].
[97] the natural number literal 0.
[98] [89] applied to [97].
[99] [92] applied to [97].
[100] [98] applied to [99].
[101] [88] applied to [100].
[102] [96] applied to [101].
[103] [84] applied to [102].
[104] the constant of_decide_eq_true.
[105] the constant Bool.
[106] [2] applied to [105].
[107] the constant Lean.Omega.Constraint.isImpossible.
[108] [107] applied to [102].
[109] [106] applied to [108].
[110] the constant Bool.true.
[111] [109] applied to [110].
[112] [104] applied to [111].
[113] the constant instDecidableEqBool.
[114] [113] applied to [108].
[115] [114] applied to [110].
[116] [112] applied to [115].
[117] the constant id at universe levels (0).
[118] the constant Decidable.decide.
[119] [118] applied to [111].
[120] [119] applied to [115].
[121] [106] applied to [120].
[122] [121] applied to [110].
[123] [117] applied to [122].
[124] the constant Eq.refl at universe levels (1).
[125] [124] applied to [105].
[126] [125] applied to [110].
[127] [123] applied to [126].
[128] [116] applied to [127].
[129] [103] applied to [128].
[130] the constant List.cons at universe levels (0).
[131] [130] applied to [87].
[132] [131] applied to [100].
[133] the constant List.nil at universe levels (0).
[134] [133] applied to [87].
[135] [132] applied to [134].
[136] [132] applied to [135].
[137] [132] applied to [136].
[138] [132] applied to [137].
[139] [129] applied to [138].
[140] the constant Lean.Omega.Coeffs.ofList.
[141] the constant Nat.cast at universe levels (0).
[142] [141] applied to [87].
[143] the constant instNatCastInt.
[144] [142] applied to [143].
[145] the variable bound 7 binders out (0 = nearest).
[146] [144] applied to [145].
[147] [131] applied to [146].
[148] [144] applied to [39].
[149] [131] applied to [148].
[150] [144] applied to [63].
[151] [131] applied to [150].
[152] [144] applied to [26].
[153] [131] applied to [152].
[154] [153] applied to [134].
[155] [151] applied to [154].
[156] [149] applied to [155].
[157] [147] applied to [156].
[158] [140] applied to [157].
[159] [139] applied to [158].
[160] the constant Lean.Omega.tidy_sat.
[161] the constant Option.none at universe levels (0).
[162] [161] applied to [87].
[163] [96] applied to [162].
[164] [160] applied to [163].
[165] [164] applied to [138].
[166] [165] applied to [158].
[167] the constant Lean.Omega.combo_sat'.
[168] [85] applied to [101].
[169] [168] applied to [101].
[170] [167] applied to [169].
[171] [170] applied to [163].
[172] [171] applied to [94].
[173] [131] applied to [94].
[174] the constant Neg.neg at universe levels (0).
[175] [174] applied to [87].
[176] the constant Int.instNegInt.
[177] [175] applied to [176].
[178] [89] applied to [17].
[179] [92] applied to [17].
[180] [178] applied to [179].
[181] [177] applied to [180].
[182] [131] applied to [181].
[183] [182] applied to [134].
[184] [173] applied to [183].
[185] [132] applied to [184].
[186] [132] applied to [185].
[187] [172] applied to [186].
[188] [187] applied to [94].
[189] [177] applied to [94].
[190] [131] applied to [189].
[191] [131] applied to [180].
[192] [191] applied to [134].
[193] [190] applied to [192].
[194] [132] applied to [193].
[195] [132] applied to [194].
[196] [188] applied to [195].
[197] [196] applied to [158].
[198] the constant Lean.Omega.Constraint.addEquality_sat.
[199] [198] applied to [100].
[200] [199] applied to [186].
[201] [200] applied to [158].
[202] the constant Eq.trans at universe levels (1).
[203] [202] applied to [87].
[204] the constant Lean.Omega.LinearCombo.eval.
[205] the constant HSub.hSub at universe levels (0, 0, 0).
[206] the constant Lean.Omega.LinearCombo.
[207] [205] applied to [206].
[208] [207] applied to [206].
[209] [208] applied to [206].
[210] the constant instHSub at universe levels (0).
[211] [210] applied to [206].
[212] the constant Lean.Omega.LinearCombo.instSub.
[213] [211] applied to [212].
[214] [209] applied to [213].
[215] the constant Lean.Omega.LinearCombo.mk.
[216] [215] applied to [100].
[217] [173] applied to [134].
[218] [132] applied to [217].
[219] [132] applied to [218].
[220] [216] applied to [219].
[221] [214] applied to [220].
[222] [132] applied to [192].
[223] [132] applied to [222].
[224] [132] applied to [223].
[225] [216] applied to [224].
[226] [221] applied to [225].
[227] [204] applied to [226].
[228] [227] applied to [158].
[229] [203] applied to [228].
[230] [205] applied to [87].
[231] [230] applied to [87].
[232] [231] applied to [87].
[233] [210] applied to [87].
[234] the constant Int.instSub.
[235] [233] applied to [234].
[236] [232] applied to [235].
[237] [236] applied to [150].
[238] [22] applied to [26].
[239] [144] applied to [238].
[240] [237] applied to [239].
[241] [229] applied to [240].
[242] [241] applied to [100].
[243] the constant Eq.symm at universe levels (1).
[244] [243] applied to [87].
[245] [244] applied to [240].
[246] [245] applied to [228].
[247] [203] applied to [240].
[248] the constant Lean.Omega.LinearCombo.coordinate.
[249] [248] applied to [21].
[250] [204] applied to [249].
[251] [250] applied to [158].
[252] [236] applied to [251].
[253] the constant Lean.Omega.LinearCombo.mul.
[254] [215] applied to [180].
[255] [254] applied to [134].
[256] [253] applied to [255].
[257] [132] applied to [219].
[258] [216] applied to [257].
[259] [256] applied to [258].
[260] [204] applied to [259].
[261] [260] applied to [158].
[262] [252] applied to [261].
[263] [247] applied to [262].
[264] [263] applied to [228].
[265] the constant Lean.Omega.Int.sub_congr.
[266] [265] applied to [150].
[267] [266] applied to [251].
[268] [267] applied to [239].
[269] [268] applied to [261].
[270] [244] applied to [251].
[271] [270] applied to [150].
[272] the constant Lean.Omega.LinearCombo.coordinate_eval_2.
[273] [272] applied to [146].
[274] [273] applied to [148].
[275] [274] applied to [150].
[276] [275] applied to [154].
[277] [271] applied to [276].
[278] [269] applied to [277].
[279] [203] applied to [239].
[280] [6] applied to [87].
[281] [280] applied to [87].
[282] [281] applied to [87].
[283] [10] applied to [87].
[284] the constant Int.instMul.
[285] [283] applied to [284].
[286] [282] applied to [285].
[287] [144] applied to [21].
[288] [286] applied to [287].
[289] [288] applied to [152].
[290] [279] applied to [289].
[291] [290] applied to [261].
[292] the constant Int.natCast_mul.
[293] [292] applied to [21].
[294] [293] applied to [26].
[295] [291] applied to [294].
[296] [203] applied to [289].
[297] [204] applied to [255].
[298] [297] applied to [158].
[299] [286] applied to [298].
[300] the natural number literal 3.
[301] [16] applied to [300].
[302] [19] applied to [300].
[303] [301] applied to [302].
[304] [248] applied to [303].
[305] [204] applied to [304].
[306] [305] applied to [158].
[307] [299] applied to [306].
[308] [296] applied to [307].
[309] [308] applied to [261].
[310] the constant Lean.Omega.Int.mul_congr.
[311] [310] applied to [287].
[312] [311] applied to [298].
[313] [312] applied to [152].
[314] [313] applied to [306].
[315] [2] applied to [87].
[316] [315] applied to [287].
[317] [316] applied to [298].
[318] [117] applied to [317].
[319] [124] applied to [87].
[320] [319] applied to [287].
[321] [318] applied to [320].
[322] [314] applied to [321].
[323] [244] applied to [306].
[324] [323] applied to [152].
[325] the constant Lean.Omega.LinearCombo.coordinate_eval_3.
[326] [325] applied to [146].
[327] [326] applied to [148].
[328] [327] applied to [150].
[329] [328] applied to [152].
[330] [329] applied to [134].
[331] [324] applied to [330].
[332] [322] applied to [331].
[333] [309] applied to [332].
[334] [244] applied to [261].
[335] [204] applied to [258].
[336] [335] applied to [158].
[337] [299] applied to [336].
[338] [334] applied to [337].
[339] the constant Lean.Omega.LinearCombo.mul_eval.
[340] [339] applied to [255].
[341] [340] applied to [258].
[342] [341] applied to [158].
[343] the constant Or.
[344] the constant Lean.Omega.Coeffs.isZero.
[345] [344] applied to [134].
[346] [343] applied to [345].
[347] [344] applied to [257].
[348] [346] applied to [347].
[349] [104] applied to [348].
[350] the constant instDecidableOr.
[351] [350] applied to [345].
[352] [351] applied to [347].
[353] the constant List.decidableBAll at universe levels (0).
[354] [353] applied to [87].
[355] [315] applied to [23].
[356] [355] applied to [100].
[357] the function of one explicit argument "_a" of type [87], returning [356].
[358] [354] applied to [357].
[359] the constant Int.instDecidableEq.
[360] [359] applied to [23].
[361] [360] applied to [100].
[362] the function of one explicit argument "a" of type [87], returning [361].
[363] [358] applied to [362].
[364] [363] applied to [134].
[365] [352] applied to [364].
[366] [363] applied to [257].
[367] [365] applied to [366].
[368] [349] applied to [367].
[369] [118] applied to [348].
[370] [369] applied to [367].
[371] [106] applied to [370].
[372] [371] applied to [110].
[373] [117] applied to [372].
[374] [373] applied to [126].
[375] [368] applied to [374].
[376] [342] applied to [375].
[377] [338] applied to [376].
[378] [333] applied to [377].
[379] [295] applied to [378].
[380] [278] applied to [379].
[381] [264] applied to [380].
[382] [244] applied to [228].
[383] [204] applied to [220].
[384] [383] applied to [158].
[385] [236] applied to [384].
[386] [204] applied to [225].
[387] [386] applied to [158].
[388] [385] applied to [387].
[389] [382] applied to [388].
[390] the constant Lean.Omega.LinearCombo.sub_eval.
[391] [390] applied to [220].
[392] [391] applied to [225].
[393] [392] applied to [158].
[394] [389] applied to [393].
[395] [381] applied to [394].
[396] [246] applied to [395].
[397] [242] applied to [396].
[398] the constant Int.sub_eq_zero_of_eq.
[399] [398] applied to [150].
[400] [399] applied to [239].
[401] the constant Lean.Omega.Int.ofNat_congr.
[402] [401] applied to [63].
[403] [402] applied to [238].
[404] [403] applied to [4].
[405] [400] applied to [404].
[406] [397] applied to [405].
[407] [201] applied to [406].
[408] [197] applied to [407].
[409] [172] applied to [184].
[410] [409] applied to [94].
[411] [191] applied to [193].
[412] [190] applied to [411].
[413] [410] applied to [412].
[414] [413] applied to [158].
[415] [199] applied to [184].
[416] [415] applied to [158].
[417] [216] applied to [217].
[418] [214] applied to [417].
[419] [216] applied to [222].
[420] [418] applied to [419].
[421] [204] applied to [420].
[422] [421] applied to [158].
[423] [203] applied to [422].
[424] [236] applied to [146].
[425] [22] applied to [39].
[426] [144] applied to [425].
[427] [424] applied to [426].
[428] [423] applied to [427].
[429] [428] applied to [100].
[430] [244] applied to [427].
[431] [430] applied to [422].
[432] [203] applied to [427].
[433] [16] applied to [97].
[434] [19] applied to [97].
[435] [433] applied to [434].
[436] [248] applied to [435].
[437] [204] applied to [436].
[438] [437] applied to [158].
[439] [236] applied to [438].
[440] [216] applied to [218].
[441] [256] applied to [440].
[442] [204] applied to [441].
[443] [442] applied to [158].
[444] [439] applied to [443].
[445] [432] applied to [444].
[446] [445] applied to [422].
[447] [265] applied to [146].
[448] [447] applied to [438].
[449] [448] applied to [426].
[450] [449] applied to [443].
[451] [244] applied to [438].
[452] [451] applied to [146].
[453] the constant Lean.Omega.LinearCombo.coordinate_eval_0.
[454] [453] applied to [146].
[455] [454] applied to [156].
[456] [452] applied to [455].
[457] [450] applied to [456].
[458] [203] applied to [426].
[459] [288] applied to [148].
[460] [458] applied to [459].
[461] [460] applied to [443].
[462] [293] applied to [39].
[463] [461] applied to [462].
[464] [203] applied to [459].
[465] [16] applied to [90].
[466] [19] applied to [90].
[467] [465] applied to [466].
[468] [248] applied to [467].
[469] [204] applied to [468].
[470] [469] applied to [158].
[471] [299] applied to [470].
[472] [464] applied to [471].
[473] [472] applied to [443].
[474] [312] applied to [148].
[475] [474] applied to [470].
[476] [475] applied to [321].
[477] [244] applied to [470].
[478] [477] applied to [148].
[479] the constant Lean.Omega.LinearCombo.coordinate_eval_1.
[480] [479] applied to [146].
[481] [480] applied to [148].
[482] [481] applied to [155].
[483] [478] applied to [482].
[484] [476] applied to [483].
[485] [473] applied to [484].
[486] [244] applied to [443].
[487] [204] applied to [440].
[488] [487] applied to [158].
[489] [299] applied to [488].
[490] [486] applied to [489].
[491] [340] applied to [440].
[492] [491] applied to [158].
[493] [344] applied to [218].
[494] [346] applied to [493].
[495] [104] applied to [494].
[496] [351] applied to [493].
[497] [496] applied to [364].
[498] [363] applied to [218].
[499] [497] applied to [498].
[500] [495] applied to [499].
[501] [118] applied to [494].
[502] [501] applied to [499].
[503] [106] applied to [502].
[504] [503] applied to [110].
[505] [117] applied to [504].
[506] [505] applied to [126].
[507] [500] applied to [506].
[508] [492] applied to [507].
[509] [490] applied to [508].
[510] [485] applied to [509].
[511] [463] applied to [510].
[512] [457] applied to [511].
[513] [446] applied to [512].
[514] [244] applied to [422].
[515] [204] applied to [417].
[516] [515] applied to [158].
[517] [236] applied to [516].
[518] [204] applied to [419].
[519] [518] applied to [158].
[520] [517] applied to [519].
[521] [514] applied to [520].
[522] [390] applied to [417].
[523] [522] applied to [419].
[524] [523] applied to [158].
[525] [521] applied to [524].
[526] [513] applied to [525].
[527] [431] applied to [526].
[528] [429] applied to [527].
[529] [398] applied to [146].
[530] [529] applied to [426].
[531] [401] applied to [145].
[532] [531] applied to [425].
[533] [532] applied to [41].
[534] [530] applied to [533].
[535] [528] applied to [534].
[536] [416] applied to [535].
[537] [414] applied to [536].
[538] the constant Lean.Omega.Constraint.addInequality_sat.
[539] [538] applied to [189].
[540] [539] applied to [412].
[541] [540] applied to [158].
[542] the constant le_of_le_of_eq at universe levels (0).
[543] [542] applied to [87].
[544] [543] applied to [100].
[545] [40] applied to [26].
[546] [22] applied to [545].
[547] [144] applied to [546].
[548] [236] applied to [547].
[549] [30] applied to [87].
[550] [549] applied to [87].
[551] [550] applied to [87].
[552] [34] applied to [87].
[553] the constant Int.instAdd.
[554] [552] applied to [553].
[555] [551] applied to [554].
[556] [38] applied to [145].
[557] [556] applied to [63].
[558] [144] applied to [557].
[559] [555] applied to [558].
[560] [559] applied to [94].
[561] [548] applied to [560].
[562] [544] applied to [561].
[563] [191] applied to [222].
[564] [132] applied to [563].
[565] [216] applied to [564].
[566] [214] applied to [565].
[567] [215] applied to [94].
[568] [173] applied to [218].
[569] [567] applied to [568].
[570] [566] applied to [569].
[571] [204] applied to [570].
[572] [571] applied to [158].
[573] [562] applied to [572].
[574] the constant Int.instLEInt.
[575] [573] applied to [574].
[576] the constant Int.sub_nonneg_of_le.
[577] [576] applied to [547].
[578] [577] applied to [560].
[579] the constant Int.add_one_le_of_lt.
[580] [579] applied to [558].
[581] [580] applied to [547].
[582] the constant Lean.Omega.Int.ofNat_lt_of_lt.
[583] [582] applied to [557].
[584] [583] applied to [546].
[585] [584] applied to [23].
[586] [581] applied to [585].
[587] [578] applied to [586].
[588] [575] applied to [587].
[589] [203] applied to [561].
[590] [132] applied to [568].
[591] [216] applied to [590].
[592] [256] applied to [591].
[593] [204] applied to [592].
[594] [593] applied to [158].
[595] [236] applied to [594].
[596] [30] applied to [206].
[597] [596] applied to [206].
[598] [597] applied to [206].
[599] [34] applied to [206].
[600] the constant Lean.Omega.LinearCombo.instAdd.
[601] [599] applied to [600].
[602] [598] applied to [601].
[603] [216] applied to [568].
[604] [602] applied to [603].
[605] [567] applied to [134].
[606] [604] applied to [605].
[607] [204] applied to [606].
[608] [607] applied to [158].
[609] [595] applied to [608].
[610] [589] applied to [609].
[611] [610] applied to [572].
[612] [265] applied to [547].
[613] [612] applied to [594].
[614] [613] applied to [560].
[615] [614] applied to [608].
[616] [203] applied to [547].
[617] [144] applied to [545].
[618] [288] applied to [617].
[619] [616] applied to [618].
[620] [619] applied to [594].
[621] [293] applied to [545].
[622] [620] applied to [621].
[623] [203] applied to [618].
[624] [602] applied to [440].
[625] [624] applied to [258].
[626] [204] applied to [625].
[627] [626] applied to [158].
[628] [299] applied to [627].
[629] [623] applied to [628].
[630] [629] applied to [594].
[631] [312] applied to [617].
[632] [631] applied to [627].
[633] [632] applied to [321].
[634] [203] applied to [617].
[635] [555] applied to [148].
[636] [635] applied to [152].
[637] [634] applied to [636].
[638] [637] applied to [627].
[639] the constant Int.natCast_add.
[640] [639] applied to [39].
[641] [640] applied to [26].
[642] [638] applied to [641].
[643] [203] applied to [636].
[644] [555] applied to [470].
[645] [644] applied to [306].
[646] [643] applied to [645].
[647] [646] applied to [627].
[648] the constant Lean.Omega.Int.add_congr.
[649] [648] applied to [148].
[650] [649] applied to [470].
[651] [650] applied to [152].
[652] [651] applied to [306].
[653] [652] applied to [483].
[654] [653] applied to [331].
[655] [647] applied to [654].
[656] [244] applied to [627].
[657] [555] applied to [488].
[658] [657] applied to [336].
[659] [656] applied to [658].
[660] the constant Lean.Omega.LinearCombo.add_eval.
[661] [660] applied to [440].
[662] [661] applied to [258].
[663] [662] applied to [158].
[664] [659] applied to [663].
[665] [655] applied to [664].
[666] [642] applied to [665].
[667] [633] applied to [666].
[668] [630] applied to [667].
[669] [244] applied to [594].
[670] [204] applied to [591].
[671] [670] applied to [158].
[672] [299] applied to [671].
[673] [669] applied to [672].
[674] [340] applied to [591].
[675] [674] applied to [158].
[676] [344] applied to [590].
[677] [346] applied to [676].
[678] [104] applied to [677].
[679] [351] applied to [676].
[680] [679] applied to [364].
[681] [363] applied to [590].
[682] [680] applied to [681].
[683] [678] applied to [682].
[684] [118] applied to [677].
[685] [684] applied to [682].
[686] [106] applied to [685].
[687] [686] applied to [110].
[688] [117] applied to [687].
[689] [688] applied to [126].
[690] [683] applied to [689].
[691] [675] applied to [690].
[692] [673] applied to [691].
[693] [668] applied to [692].
[694] [622] applied to [693].
[695] [615] applied to [694].
[696] [203] applied to [560].
[697] [602] applied to [417].
[698] [697] applied to [220].
[699] [204] applied to [698].
[700] [699] applied to [158].
[701] [555] applied to [700].
[702] [204] applied to [605].
[703] [702] applied to [158].
[704] [701] applied to [703].
[705] [696] applied to [704].
[706] [705] applied to [608].
[707] [648] applied to [558].
[708] [707] applied to [700].
[709] [708] applied to [94].
[710] [709] applied to [703].
[711] [203] applied to [558].
[712] [555] applied to [146].
[713] [712] applied to [150].
[714] [711] applied to [713].
[715] [714] applied to [700].
[716] [639] applied to [145].
[717] [716] applied to [63].
[718] [715] applied to [717].
[719] [203] applied to [713].
[720] [555] applied to [438].
[721] [720] applied to [251].
[722] [719] applied to [721].
[723] [722] applied to [700].
[724] [648] applied to [146].
[725] [724] applied to [438].
[726] [725] applied to [150].
[727] [726] applied to [251].
[728] [727] applied to [456].
[729] [728] applied to [277].
[730] [723] applied to [729].
[731] [244] applied to [700].
[732] [555] applied to [516].
[733] [732] applied to [384].
[734] [731] applied to [733].
[735] [660] applied to [417].
[736] [735] applied to [220].
[737] [736] applied to [158].
[738] [734] applied to [737].
[739] [730] applied to [738].
[740] [718] applied to [739].
[741] [710] applied to [740].
[742] [315] applied to [94].
[743] [742] applied to [703].
[744] [117] applied to [743].
[745] [319] applied to [94].
[746] [744] applied to [745].
[747] [741] applied to [746].
[748] [706] applied to [747].
[749] [244] applied to [608].
[750] [204] applied to [603].
[751] [750] applied to [158].
[752] [555] applied to [751].
[753] [752] applied to [703].
[754] [749] applied to [753].
[755] [660] applied to [603].
[756] [755] applied to [605].
[757] [756] applied to [158].
[758] [754] applied to [757].
[759] [748] applied to [758].
[760] [695] applied to [759].
[761] [611] applied to [760].
[762] [244] applied to [572].
[763] [204] applied to [565].
[764] [763] applied to [158].
[765] [236] applied to [764].
[766] [204] applied to [569].
[767] [766] applied to [158].
[768] [765] applied to [767].
[769] [762] applied to [768].
[770] [390] applied to [565].
[771] [770] applied to [569].
[772] [771] applied to [158].
[773] [769] applied to [772].
[774] [761] applied to [773].
[775] [588] applied to [774].
[776] [541] applied to [775].
[777] [537] applied to [776].
[778] [408] applied to [777].
[779] [166] applied to [778].
[780] [159] applied to [779].
[781] the function of one explicit argument "h₁" of type [70], returning [780].
[782] [83] applied to [781].
[783] [171] applied to [189].
[784] [783] applied to [186].
[785] [784] applied to [94].
[786] [785] applied to [186].
[787] [786] applied to [158].
[788] [787] applied to [407].
[789] [783] applied to [184].
[790] [789] applied to [94].
[791] [182] applied to [184].
[792] [173] applied to [791].
[793] [790] applied to [792].
[794] [793] applied to [158].
[795] [794] applied to [536].
[796] [539] applied to [792].
[797] [796] applied to [158].
[798] [236] applied to [558].
[799] [555] applied to [547].
[800] [799] applied to [94].
[801] [798] applied to [800].
[802] [544] applied to [801].
[803] [214] applied to [603].
[804] [567] applied to [564].
[805] [803] applied to [804].
[806] [204] applied to [805].
[807] [806] applied to [158].
[808] [802] applied to [807].
[809] [808] applied to [574].
[810] [576] applied to [558].
[811] [810] applied to [800].
[812] [579] applied to [547].
[813] [812] applied to [558].
[814] [582] applied to [546].
[815] [814] applied to [557].
[816] [815] applied to [23].
[817] [813] applied to [816].
[818] [811] applied to [817].
[819] [809] applied to [818].
[820] [203] applied to [801].
[821] [236] applied to [700].
[822] [602] applied to [565].
[823] [822] applied to [605].
[824] [204] applied to [823].
[825] [824] applied to [158].
[826] [821] applied to [825].
[827] [820] applied to [826].
[828] [827] applied to [807].
[829] [265] applied to [558].
[830] [829] applied to [700].
[831] [830] applied to [800].
[832] [831] applied to [825].
[833] [832] applied to [740].
[834] [203] applied to [800].
[835] [555] applied to [594].
[836] [835] applied to [703].
[837] [834] applied to [836].
[838] [837] applied to [825].
[839] [648] applied to [547].
[840] [839] applied to [594].
[841] [840] applied to [94].
[842] [841] applied to [703].
[843] [842] applied to [694].
[844] [843] applied to [746].
[845] [838] applied to [844].
[846] [244] applied to [825].
[847] [555] applied to [764].
[848] [847] applied to [703].
[849] [846] applied to [848].
[850] [660] applied to [565].
[851] [850] applied to [605].
[852] [851] applied to [158].
[853] [849] applied to [852].
[854] [845] applied to [853].
[855] [833] applied to [854].
[856] [828] applied to [855].
[857] [244] applied to [807].
[858] [236] applied to [751].
[859] [204] applied to [804].
[860] [859] applied to [158].
[861] [858] applied to [860].
[862] [857] applied to [861].
[863] [390] applied to [603].
[864] [863] applied to [804].
[865] [864] applied to [158].
[866] [862] applied to [865].
[867] [856] applied to [866].
[868] [819] applied to [867].
[869] [797] applied to [868].
[870] [795] applied to [869].
[871] [788] applied to [870].
[872] [166] applied to [871].
[873] [159] applied to [872].
[874] the function of one explicit argument "h₂" of type [76], returning [873].
[875] [782] applied to [874].
[876] the function of one explicit argument "a._@._internal.0.Structures.1123512779._hygCtx._hyg.90" of type [49], returning [875].
[877] the function of one explicit argument "hy" of type [28], returning [876].
[878] the function of one explicit argument "y" of type [1], returning [877].
[879] the function of one explicit argument "hx" of type [25], returning [878].
[880] the function of one explicit argument "x" of type [1], returning [879].
[881] the function of one implicit argument "b" of type [1], returning [880].
[882] the function of one implicit argument "a" of type [1], returning [881].
The value (proof or definition) of even_add._proof_1_3 is [882].
```

## Declaration `even_add.match_1_1`

Axioms used: none.

```text
[1] the constant Nat.
[2] the constant Even'.
[3] the variable bound 0 binders out (0 = nearest).
[4] [2] applied to [3].
[5] the universe Sort 0.
[6] for every explicit argument "h._@.Structures.1123512779._hygCtx.22.Structures.1123512779._hygCtx._hyg.34" of type [4], the type [5].
[7] the variable bound 1 binders out (0 = nearest).
[8] [2] applied to [7].
[9] the constant Eq at universe levels (1).
[10] [9] applied to [1].
[11] the variable bound 3 binders out (0 = nearest).
[12] [10] applied to [11].
[13] the constant HMul.hMul at universe levels (0, 0, 0).
[14] [13] applied to [1].
[15] [14] applied to [1].
[16] [15] applied to [1].
[17] the constant instHMul at universe levels (0).
[18] [17] applied to [1].
[19] the constant instMulNat.
[20] [18] applied to [19].
[21] [16] applied to [20].
[22] the constant OfNat.ofNat at universe levels (0).
[23] [22] applied to [1].
[24] the natural number literal 2.
[25] [23] applied to [24].
[26] the constant instOfNatNat.
[27] [26] applied to [24].
[28] [25] applied to [27].
[29] [21] applied to [28].
[30] [29] applied to [3].
[31] [12] applied to [30].
[32] the constant Exists.intro at universe levels (1).
[33] [32] applied to [1].
[34] the variable bound 5 binders out (0 = nearest).
[35] [10] applied to [34].
[36] [35] applied to [30].
[37] the function of one explicit argument "k" of type [1], returning [36].
[38] [33] applied to [37].
[39] [38] applied to [7].
[40] [39] applied to [3].
[41] [11] applied to [40].
[42] for every explicit argument "hx" of type [31], the type [41].
[43] for every explicit argument "x" of type [1], the type [42].
[44] the variable bound 2 binders out (0 = nearest).
[45] [44] applied to [7].
[46] for every explicit argument "h_1" of type [43], the type [45].
[47] for every explicit argument "h._@.Structures.1123512779._hygCtx.22.Structures.1123512779._hygCtx._hyg.34" of type [8], the type [46].
[48] for every explicit argument "motive" of type [6], the type [47].
[49] for every implicit argument "a" of type [1], the type [48].
The type (statement) of even_add.match_1_1 is [49].
[50] the constant Exists.casesOn at universe levels (1).
[51] [50] applied to [1].
[52] the variable bound 4 binders out (0 = nearest).
[53] [10] applied to [52].
[54] [53] applied to [30].
[55] the function of one explicit argument "k" of type [1], returning [54].
[56] [51] applied to [55].
[57] [2] applied to [11].
[58] [11] applied to [3].
[59] the function of one explicit argument "x" of type [57], returning [58].
[60] [56] applied to [59].
[61] [60] applied to [7].
[62] [45] applied to [3].
[63] the function of one explicit argument "h._@.Structures.1123512779._hygCtx._hyg.44" of type [54], returning [62].
[64] the function of one explicit argument "w._@.Structures.1123512779._hygCtx._hyg.43" of type [1], returning [63].
[65] [61] applied to [64].
[66] the function of one explicit argument "h_1" of type [43], returning [65].
[67] the function of one explicit argument "h._@.Structures.1123512779._hygCtx.22.Structures.1123512779._hygCtx._hyg.34" of type [8], returning [66].
[68] the function of one explicit argument "motive" of type [6], returning [67].
[69] the function of one implicit argument "a" of type [1], returning [68].
The value (proof or definition) of even_add.match_1_1 is [69].
```

## Declaration `sigma_ex._proof_1`

Axioms used: propext.

```text
[1] the constant NeZero at universe levels (0).
[2] the constant Nat.
[3] [1] applied to [2].
[4] the constant Zero.ofOfNat0 at universe levels (0).
[5] [4] applied to [2].
[6] the constant instOfNatNat.
[7] the natural number literal 0.
[8] [6] applied to [7].
[9] [5] applied to [8].
[10] [3] applied to [9].
[11] the constant HAdd.hAdd at universe levels (0, 0, 0).
[12] [11] applied to [2].
[13] [12] applied to [2].
[14] [13] applied to [2].
[15] the constant instHAdd at universe levels (0).
[16] [15] applied to [2].
[17] the constant instAddNat.
[18] [16] applied to [17].
[19] [14] applied to [18].
[20] the constant OfNat.ofNat at universe levels (0).
[21] [20] applied to [2].
[22] [21] applied to [7].
[23] [22] applied to [8].
[24] [19] applied to [23].
[25] the natural number literal 1.
[26] [21] applied to [25].
[27] [6] applied to [25].
[28] [26] applied to [27].
[29] [24] applied to [28].
[30] [10] applied to [29].
The type (statement) of sigma_ex._proof_1 is [30].
[31] the constant instNeZeroNatHAdd_1.
[32] [31] applied to [23].
[33] [32] applied to [28].
[34] the constant Nat.instNeZeroSucc.
[35] [34] applied to [23].
[36] [33] applied to [35].
The value (proof or definition) of sigma_ex._proof_1 is [36].
```

## Declaration `Pos.double._proof_2`

Axioms used: Quot.sound, propext.

```text
[1] the constant Pos.
[2] the constant GT.gt at universe levels (0).
[3] the constant Nat.
[4] [2] applied to [3].
[5] the constant instLTNat.
[6] [4] applied to [5].
[7] the constant HMul.hMul at universe levels (0, 0, 0).
[8] [7] applied to [3].
[9] [8] applied to [3].
[10] [9] applied to [3].
[11] the constant instHMul at universe levels (0).
[12] [11] applied to [3].
[13] the constant instMulNat.
[14] [12] applied to [13].
[15] [10] applied to [14].
[16] the constant Pos.val.
[17] the variable bound 0 binders out (0 = nearest).
[18] [16] applied to [17].
[19] [15] applied to [18].
[20] the constant OfNat.ofNat at universe levels (0).
[21] [20] applied to [3].
[22] the natural number literal 2.
[23] [21] applied to [22].
[24] the constant instOfNatNat.
[25] [24] applied to [22].
[26] [23] applied to [25].
[27] [19] applied to [26].
[28] [6] applied to [27].
[29] the natural number literal 0.
[30] [21] applied to [29].
[31] [24] applied to [29].
[32] [30] applied to [31].
[33] [28] applied to [32].
[34] for every explicit argument "p" of type [1], the type [33].
The type (statement) of Pos.double._proof_2 is [34].
[35] [6] applied to [18].
[36] [35] applied to [32].
[37] the constant Pos.pos.
[38] [37] applied to [17].
[39] the constant Decidable.byContradiction.
[40] the variable bound 1 binders out (0 = nearest).
[41] [16] applied to [40].
[42] [15] applied to [41].
[43] [42] applied to [26].
[44] [6] applied to [43].
[45] [44] applied to [32].
[46] [39] applied to [45].
[47] the constant Nat.decLt.
[48] [47] applied to [32].
[49] [48] applied to [43].
[50] [46] applied to [49].
[51] the constant Not.
[52] [51] applied to [45].
[53] the constant Pos.double._proof_1.
[54] the variable bound 2 binders out (0 = nearest).
[55] [53] applied to [54].
[56] [55] applied to [40].
[57] [56] applied to [17].
[58] the function of one explicit argument "a._@._internal.0.Structures.454633666._hygCtx._hyg.30" of type [52], returning [57].
[59] [50] applied to [58].
[60] letting "this" of type [36] be [38], the term [59].
[61] the function of one explicit argument "p" of type [1], returning [60].
The value (proof or definition) of Pos.double._proof_2 is [61].
```

## Declaration `fib.match_1`

Axioms used: none.

Universe parameters: u_1.

```text
[1] the constant Nat.
[2] the universe Sort u_1.
[3] for every explicit argument "x._@.Init.Prelude.427477602._hygCtx.10.Init.Prelude.427477602._hygCtx._hyg.21" of type [1], the type [2].
[4] the constant Unit.
[5] the variable bound 2 binders out (0 = nearest).
[6] the constant OfNat.ofNat at universe levels (0).
[7] [6] applied to [1].
[8] the natural number literal 0.
[9] [7] applied to [8].
[10] the constant instOfNatNat.
[11] [10] applied to [8].
[12] [9] applied to [11].
[13] [5] applied to [12].
[14] for every explicit argument "_" of type [4], the type [13].
[15] the variable bound 3 binders out (0 = nearest).
[16] the natural number literal 1.
[17] [7] applied to [16].
[18] [10] applied to [16].
[19] [17] applied to [18].
[20] [15] applied to [19].
[21] for every explicit argument "_" of type [4], the type [20].
[22] the variable bound 4 binders out (0 = nearest).
[23] the constant Nat.succ.
[24] the variable bound 0 binders out (0 = nearest).
[25] [23] applied to [24].
[26] [23] applied to [25].
[27] [22] applied to [26].
[28] for every explicit argument "a" of type [1], the type [27].
[29] [22] applied to [15].
[30] for every explicit argument "h_3" of type [28], the type [29].
[31] for every explicit argument "h_2" of type [21], the type [30].
[32] for every explicit argument "h_1" of type [14], the type [31].
[33] for every explicit argument "x._@.Init.Data.Nat.Lemmas.541537672._hygCtx.26.Init.Data.Nat.Lemmas.541537672._hygCtx._hyg.37" of type [1], the type [32].
[34] for every explicit argument "motive" of type [3], the type [33].
The type (statement) of fib.match_1 is [34].
[35] the constant Nat.casesOn at universe levels (u_1).
[36] the variable bound 5 binders out (0 = nearest).
[37] [36] applied to [24].
[38] the function of one explicit argument "v" of type [1], returning [37].
[39] [35] applied to [38].
[40] [39] applied to [15].
[41] the constant Unit.unit.
[42] [5] applied to [41].
[43] [40] applied to [42].
[44] the variable bound 6 binders out (0 = nearest).
[45] [44] applied to [25].
[46] the function of one explicit argument "x" of type [1], returning [45].
[47] [35] applied to [46].
[48] [47] applied to [24].
[49] [48] applied to [42].
[50] [5] applied to [24].
[51] the function of one explicit argument "a._@._internal._hyg.0" of type [1], returning [50].
[52] [49] applied to [51].
[53] the function of one explicit argument "n._@.Structures.632112219._hygCtx._hyg.46" of type [1], returning [52].
[54] [43] applied to [53].
[55] the function of one explicit argument "h_3" of type [28], returning [54].
[56] the function of one explicit argument "h_2" of type [21], returning [55].
[57] the function of one explicit argument "h_1" of type [14], returning [56].
[58] the function of one explicit argument "x._@.Structures.632112219._hygCtx.5.Structures.632112219._hygCtx._hyg.16" of type [1], returning [57].
[59] the function of one explicit argument "motive" of type [3], returning [58].
The value (proof or definition) of fib.match_1 is [59].
```

## Declaration `sumTo.go.match_1`

Axioms used: none.

Universe parameters: u_1.

```text
[1] the constant Nat.
[2] the universe Sort u_1.
[3] for every explicit argument "x._@.Init.Prelude.427477602._hygCtx.10.Init.Prelude.427477602._hygCtx._hyg.21" of type [1], the type [2].
[4] for every explicit argument "x._@.Init.Prelude.2075127268._hygCtx.13.Init.Prelude.2075127268._hygCtx._hyg.32" of type [1], the type [3].
[5] the variable bound 3 binders out (0 = nearest).
[6] the constant OfNat.ofNat at universe levels (0).
[7] [6] applied to [1].
[8] the natural number literal 0.
[9] [7] applied to [8].
[10] the constant instOfNatNat.
[11] [10] applied to [8].
[12] [9] applied to [11].
[13] [5] applied to [12].
[14] the variable bound 0 binders out (0 = nearest).
[15] [13] applied to [14].
[16] for every explicit argument "x._@.Init.Prelude.342371235._hygCtx._hyg.38" of type [1], the type [15].
[17] the variable bound 5 binders out (0 = nearest).
[18] the constant Nat.succ.
[19] the variable bound 1 binders out (0 = nearest).
[20] [18] applied to [19].
[21] [17] applied to [20].
[22] [21] applied to [14].
[23] for every explicit argument "x._@.Init.Data.Nat.Div.Basic.3986406637._hygCtx._hyg.59" of type [1], the type [22].
[24] for every explicit argument "n._@.Init.Data.Nat.Div.Basic.3986406637._hygCtx._hyg.58" of type [1], the type [23].
[25] the variable bound 4 binders out (0 = nearest).
[26] [25] applied to [5].
[27] the variable bound 2 binders out (0 = nearest).
[28] [26] applied to [27].
[29] for every explicit argument "h_2" of type [24], the type [28].
[30] for every explicit argument "h_1" of type [16], the type [29].
[31] for every explicit argument "m._@.Init.Data.Nat.Div.Basic.3986406637._hygCtx._hyg.38" of type [1], the type [30].
[32] for every explicit argument "n._@.Init.Data.Nat.Div.Basic.3986406637._hygCtx._hyg.36" of type [1], the type [31].
[33] for every explicit argument "motive" of type [4], the type [32].
The type (statement) of sumTo.go.match_1 is [33].
[34] the constant Nat.casesOn at universe levels (u_1).
[35] [17] applied to [14].
[36] [35] applied to [5].
[37] the function of one explicit argument "x" of type [1], returning [36].
[38] [34] applied to [37].
[39] [38] applied to [5].
[40] [19] applied to [27].
[41] [39] applied to [40].
[42] [19] applied to [14].
[43] [42] applied to [5].
[44] the function of one explicit argument "n._@.Init.Prelude.1142075583._hygCtx._hyg.66" of type [1], returning [43].
[45] [41] applied to [44].
[46] the function of one explicit argument "h_2" of type [24], returning [45].
[47] the function of one explicit argument "h_1" of type [16], returning [46].
[48] the function of one explicit argument "x._@.Structures.2799588780._hygCtx.11.Structures.2799588780._hygCtx._hyg.32" of type [1], returning [47].
[49] the function of one explicit argument "x._@.Structures.2799588780._hygCtx.10.Structures.2799588780._hygCtx._hyg.29" of type [1], returning [48].
[50] the function of one explicit argument "motive" of type [4], returning [49].
The value (proof or definition) of sumTo.go.match_1 is [50].
```

## Declaration `Expr.eval.match_1`

Axioms used: none.

Universe parameters: u_1.

```text
[1] the constant Expr.
[2] the universe Sort u_1.
[3] for every explicit argument "x._@.Structures.4028165292._hygCtx.5.Structures.4028165292._hygCtx._hyg.16" of type [1], the type [2].
[4] the constant Nat.
[5] the variable bound 2 binders out (0 = nearest).
[6] the constant Expr.lit.
[7] the variable bound 0 binders out (0 = nearest).
[8] [6] applied to [7].
[9] [5] applied to [8].
[10] for every explicit argument "n" of type [4], the type [9].
[11] the variable bound 4 binders out (0 = nearest).
[12] the constant Expr.add.
[13] the variable bound 1 binders out (0 = nearest).
[14] [12] applied to [13].
[15] [14] applied to [7].
[16] [11] applied to [15].
[17] for every explicit argument "b" of type [1], the type [16].
[18] for every explicit argument "a" of type [1], the type [17].
[19] the variable bound 5 binders out (0 = nearest).
[20] the constant Expr.mul.
[21] [20] applied to [13].
[22] [21] applied to [7].
[23] [19] applied to [22].
[24] for every explicit argument "b" of type [1], the type [23].
[25] for every explicit argument "a" of type [1], the type [24].
[26] the variable bound 3 binders out (0 = nearest).
[27] [11] applied to [26].
[28] for every explicit argument "mul" of type [25], the type [27].
[29] for every explicit argument "add" of type [18], the type [28].
[30] for every explicit argument "lit" of type [10], the type [29].
[31] for every explicit argument "t" of type [1], the type [30].
[32] for every explicit argument "motive" of type [3], the type [31].
The type (statement) of Expr.eval.match_1 is [32].
[33] the constant Expr.casesOn at universe levels (u_1).
[34] [19] applied to [7].
[35] the function of one explicit argument "x" of type [1], returning [34].
[36] [33] applied to [35].
[37] [36] applied to [26].
[38] [26] applied to [7].
[39] the function of one explicit argument "n" of type [4], returning [38].
[40] [37] applied to [39].
[41] [26] applied to [13].
[42] [41] applied to [7].
[43] the function of one explicit argument "b._@.Structures.4028165292._hygCtx._hyg.49" of type [1], returning [42].
[44] the function of one explicit argument "a._@.Structures.4028165292._hygCtx._hyg.48" of type [1], returning [43].
[45] [40] applied to [44].
[46] [5] applied to [13].
[47] [46] applied to [7].
[48] the function of one explicit argument "b._@.Structures.4028165292._hygCtx._hyg.51" of type [1], returning [47].
[49] the function of one explicit argument "a._@.Structures.4028165292._hygCtx._hyg.50" of type [1], returning [48].
[50] [45] applied to [49].
[51] the function of one explicit argument "h_3" of type [25], returning [50].
[52] the function of one explicit argument "h_2" of type [18], returning [51].
[53] the function of one explicit argument "h_1" of type [10], returning [52].
[54] the function of one explicit argument "x._@.Structures.4028165292._hygCtx.5.Structures.4028165292._hygCtx._hyg.16" of type [1], returning [53].
[55] the function of one explicit argument "motive" of type [3], returning [54].
The value (proof or definition) of Expr.eval.match_1 is [55].
```

## Declaration `ev_all._proof_4`

Axioms used: Quot.sound, propext.

```text
[1] the constant Nat.
[2] the constant Eq at universe levels (1).
[3] [2] applied to [1].
[4] the constant HMod.hMod at universe levels (0, 0, 0).
[5] [4] applied to [1].
[6] [5] applied to [1].
[7] [6] applied to [1].
[8] the constant instHMod at universe levels (0).
[9] [8] applied to [1].
[10] the constant Nat.instMod.
[11] [9] applied to [10].
[12] [7] applied to [11].
[13] the variable bound 0 binders out (0 = nearest).
[14] [12] applied to [13].
[15] the constant OfNat.ofNat at universe levels (0).
[16] [15] applied to [1].
[17] the natural number literal 2.
[18] [16] applied to [17].
[19] the constant instOfNatNat.
[20] [19] applied to [17].
[21] [18] applied to [20].
[22] [14] applied to [21].
[23] [3] applied to [22].
[24] the natural number literal 1.
[25] [16] applied to [24].
[26] [19] applied to [24].
[27] [25] applied to [26].
[28] [23] applied to [27].
[29] the constant Not.
[30] the constant HAdd.hAdd at universe levels (0, 0, 0).
[31] [30] applied to [1].
[32] [31] applied to [1].
[33] [32] applied to [1].
[34] the constant instHAdd at universe levels (0).
[35] [34] applied to [1].
[36] the constant instAddNat.
[37] [35] applied to [36].
[38] [33] applied to [37].
[39] the variable bound 1 binders out (0 = nearest).
[40] [38] applied to [39].
[41] [40] applied to [27].
[42] [12] applied to [41].
[43] [42] applied to [21].
[44] [3] applied to [43].
[45] the natural number literal 0.
[46] [16] applied to [45].
[47] [19] applied to [45].
[48] [46] applied to [47].
[49] [44] applied to [48].
[50] [29] applied to [49].
[51] the constant False.
[52] for every explicit argument "a._@._internal.0.Structures.2477502514._hygCtx._hyg.102" of type [50], the type [51].
[53] for every explicit argument "h" of type [28], the type [52].
[54] for every explicit argument "n" of type [1], the type [53].
The type (statement) of ev_all._proof_4 is [54].
[55] the constant Or.elim.
[56] the constant LT.lt at universe levels (0).
[57] [56] applied to [1].
[58] the constant instLTNat.
[59] [57] applied to [58].
[60] the variable bound 2 binders out (0 = nearest).
[61] [38] applied to [60].
[62] [61] applied to [27].
[63] [12] applied to [62].
[64] [63] applied to [21].
[65] [59] applied to [64].
[66] [65] applied to [48].
[67] [55] applied to [66].
[68] the constant GT.gt at universe levels (0).
[69] [68] applied to [1].
[70] [69] applied to [58].
[71] [70] applied to [64].
[72] [71] applied to [48].
[73] [67] applied to [72].
[74] [73] applied to [51].
[75] the constant Nat.lt_or_gt_of_ne.
[76] [75] applied to [64].
[77] [76] applied to [48].
[78] [77] applied to [13].
[79] [74] applied to [78].
[80] the constant Lean.Omega.Constraint.not_sat'_of_isImpossible.
[81] the constant Lean.Omega.Constraint.mk.
[82] the constant Option.some at universe levels (0).
[83] the constant Int.
[84] [82] applied to [83].
[85] the constant Neg.neg at universe levels (0).
[86] [85] applied to [83].
[87] the constant Int.instNegInt.
[88] [86] applied to [87].
[89] [15] applied to [83].
[90] [89] applied to [24].
[91] the constant instOfNat.
[92] [91] applied to [24].
[93] [90] applied to [92].
[94] [88] applied to [93].
[95] [84] applied to [94].
[96] [81] applied to [95].
[97] [89] applied to [17].
[98] [91] applied to [17].
[99] [97] applied to [98].
[100] [88] applied to [99].
[101] [84] applied to [100].
[102] [96] applied to [101].
[103] [80] applied to [102].
[104] the constant of_decide_eq_true.
[105] the constant Bool.
[106] [2] applied to [105].
[107] the constant Lean.Omega.Constraint.isImpossible.
[108] [107] applied to [102].
[109] [106] applied to [108].
[110] the constant Bool.true.
[111] [109] applied to [110].
[112] [104] applied to [111].
[113] the constant instDecidableEqBool.
[114] [113] applied to [108].
[115] [114] applied to [110].
[116] [112] applied to [115].
[117] the constant id at universe levels (0).
[118] the constant Decidable.decide.
[119] [118] applied to [111].
[120] [119] applied to [115].
[121] [106] applied to [120].
[122] [121] applied to [110].
[123] [117] applied to [122].
[124] the constant Eq.refl at universe levels (1).
[125] [124] applied to [105].
[126] [125] applied to [110].
[127] [123] applied to [126].
[128] [116] applied to [127].
[129] [103] applied to [128].
[130] the constant List.cons at universe levels (0).
[131] [130] applied to [83].
[132] [89] applied to [45].
[133] [91] applied to [45].
[134] [132] applied to [133].
[135] [131] applied to [134].
[136] [131] applied to [93].
[137] [131] applied to [94].
[138] the constant List.nil at universe levels (0).
[139] [138] applied to [83].
[140] [137] applied to [139].
[141] [136] applied to [140].
[142] [135] applied to [141].
[143] [129] applied to [142].
[144] the constant Lean.Omega.Coeffs.ofList.
[145] the constant Nat.cast at universe levels (0).
[146] [145] applied to [83].
[147] the constant instNatCastInt.
[148] [146] applied to [147].
[149] the variable bound 3 binders out (0 = nearest).
[150] [148] applied to [149].
[151] [131] applied to [150].
[152] the constant HDiv.hDiv at universe levels (0, 0, 0).
[153] [152] applied to [83].
[154] [153] applied to [83].
[155] [154] applied to [83].
[156] the constant instHDiv at universe levels (0).
[157] [156] applied to [83].
[158] the constant Int.instDiv.
[159] [157] applied to [158].
[160] [155] applied to [159].
[161] [160] applied to [150].
[162] [161] applied to [99].
[163] [131] applied to [162].
[164] [38] applied to [149].
[165] [164] applied to [27].
[166] [148] applied to [165].
[167] [160] applied to [166].
[168] [167] applied to [99].
[169] [131] applied to [168].
[170] [169] applied to [139].
[171] [163] applied to [170].
[172] [151] applied to [171].
[173] [144] applied to [172].
[174] [143] applied to [173].
[175] the constant Lean.Omega.Constraint.combine_sat'.
[176] the constant Option.none at universe levels (0).
[177] [176] applied to [83].
[178] [96] applied to [177].
[179] [175] applied to [178].
[180] [81] applied to [177].
[181] [180] applied to [101].
[182] [179] applied to [181].
[183] [182] applied to [142].
[184] [183] applied to [173].
[185] the constant Lean.Omega.tidy_sat.
[186] [81] applied to [101].
[187] [186] applied to [177].
[188] [185] applied to [187].
[189] [131] applied to [99].
[190] [131] applied to [100].
[191] [190] applied to [139].
[192] [189] applied to [191].
[193] [135] applied to [192].
[194] [188] applied to [193].
[195] [194] applied to [173].
[196] the constant Lean.Omega.combo_sat'.
[197] [84] applied to [93].
[198] [81] applied to [197].
[199] [198] applied to [197].
[200] [196] applied to [199].
[201] [200] applied to [178].
[202] [201] applied to [94].
[203] [136] applied to [191].
[204] [202] applied to [203].
[205] [204] applied to [93].
[206] [135] applied to [191].
[207] [136] applied to [206].
[208] [205] applied to [207].
[209] [208] applied to [173].
[210] the constant Lean.Omega.Constraint.addEquality_sat.
[211] [210] applied to [94].
[212] [211] applied to [203].
[213] [212] applied to [173].
[214] the constant Eq.trans at universe levels (1).
[215] [214] applied to [83].
[216] the constant Lean.Omega.LinearCombo.eval.
[217] the constant HSub.hSub at universe levels (0, 0, 0).
[218] the constant Lean.Omega.LinearCombo.
[219] [217] applied to [218].
[220] [219] applied to [218].
[221] [220] applied to [218].
[222] the constant instHSub at universe levels (0).
[223] [222] applied to [218].
[224] the constant Lean.Omega.LinearCombo.instSub.
[225] [223] applied to [224].
[226] [221] applied to [225].
[227] the constant Lean.Omega.LinearCombo.mk.
[228] [227] applied to [134].
[229] [228] applied to [203].
[230] [226] applied to [229].
[231] [227] applied to [93].
[232] [231] applied to [139].
[233] [230] applied to [232].
[234] [216] applied to [233].
[235] [234] applied to [173].
[236] [215] applied to [235].
[237] [217] applied to [83].
[238] [237] applied to [83].
[239] [238] applied to [83].
[240] [222] applied to [83].
[241] the constant Int.instSub.
[242] [240] applied to [241].
[243] [239] applied to [242].
[244] [12] applied to [149].
[245] [244] applied to [21].
[246] [148] applied to [245].
[247] [243] applied to [246].
[248] [148] applied to [27].
[249] [247] applied to [248].
[250] [236] applied to [249].
[251] [250] applied to [134].
[252] the constant Eq.symm at universe levels (1).
[253] [252] applied to [83].
[254] [253] applied to [249].
[255] [254] applied to [235].
[256] [215] applied to [249].
[257] [136] applied to [139].
[258] [228] applied to [257].
[259] [226] applied to [258].
[260] [189] applied to [139].
[261] [135] applied to [260].
[262] [228] applied to [261].
[263] [259] applied to [262].
[264] [216] applied to [263].
[265] [264] applied to [173].
[266] [243] applied to [265].
[267] [216] applied to [232].
[268] [267] applied to [173].
[269] [266] applied to [268].
[270] [256] applied to [269].
[271] [270] applied to [235].
[272] the constant Lean.Omega.Int.sub_congr.
[273] [272] applied to [246].
[274] [273] applied to [265].
[275] [274] applied to [248].
[276] [275] applied to [268].
[277] [215] applied to [246].
[278] [4] applied to [83].
[279] [278] applied to [83].
[280] [279] applied to [83].
[281] [8] applied to [83].
[282] the constant Int.instMod.
[283] [281] applied to [282].
[284] [280] applied to [283].
[285] [284] applied to [150].
[286] [148] applied to [21].
[287] [285] applied to [286].
[288] [277] applied to [287].
[289] [288] applied to [265].
[290] the constant Int.natCast_emod.
[291] [290] applied to [149].
[292] [291] applied to [21].
[293] [289] applied to [292].
[294] [285] applied to [99].
[295] [215] applied to [294].
[296] [243] applied to [150].
[297] the constant HMul.hMul at universe levels (0, 0, 0).
[298] [297] applied to [83].
[299] [298] applied to [83].
[300] [299] applied to [83].
[301] the constant instHMul at universe levels (0).
[302] [301] applied to [83].
[303] the constant Int.instMul.
[304] [302] applied to [303].
[305] [300] applied to [304].
[306] [305] applied to [99].
[307] [306] applied to [162].
[308] [296] applied to [307].
[309] [295] applied to [308].
[310] [309] applied to [265].
[311] the constant Int.emod_def.
[312] [311] applied to [150].
[313] [312] applied to [99].
[314] [310] applied to [313].
[315] [215] applied to [308].
[316] the constant Lean.Omega.LinearCombo.coordinate.
[317] [316] applied to [48].
[318] [216] applied to [317].
[319] [318] applied to [173].
[320] [243] applied to [319].
[321] the constant Lean.Omega.LinearCombo.mul.
[322] [227] applied to [99].
[323] [322] applied to [139].
[324] [321] applied to [323].
[325] [135] applied to [257].
[326] [228] applied to [325].
[327] [324] applied to [326].
[328] [216] applied to [327].
[329] [328] applied to [173].
[330] [320] applied to [329].
[331] [315] applied to [330].
[332] [331] applied to [265].
[333] [272] applied to [150].
[334] [333] applied to [319].
[335] [334] applied to [307].
[336] [335] applied to [329].
[337] [253] applied to [319].
[338] [337] applied to [150].
[339] the constant Lean.Omega.LinearCombo.coordinate_eval_0.
[340] [339] applied to [150].
[341] [340] applied to [171].
[342] [338] applied to [341].
[343] [336] applied to [342].
[344] [215] applied to [307].
[345] [216] applied to [323].
[346] [345] applied to [173].
[347] [305] applied to [346].
[348] [316] applied to [27].
[349] [216] applied to [348].
[350] [349] applied to [173].
[351] [347] applied to [350].
[352] [344] applied to [351].
[353] [352] applied to [329].
[354] the constant Lean.Omega.Int.mul_congr.
[355] [354] applied to [99].
[356] [355] applied to [346].
[357] [356] applied to [162].
[358] [357] applied to [350].
[359] [2] applied to [83].
[360] [359] applied to [99].
[361] [360] applied to [346].
[362] [117] applied to [361].
[363] [124] applied to [83].
[364] [363] applied to [99].
[365] [362] applied to [364].
[366] [358] applied to [365].
[367] [253] applied to [350].
[368] [367] applied to [162].
[369] the constant Lean.Omega.LinearCombo.coordinate_eval_1.
[370] [369] applied to [150].
[371] [370] applied to [162].
[372] [371] applied to [170].
[373] [368] applied to [372].
[374] [366] applied to [373].
[375] [353] applied to [374].
[376] [253] applied to [329].
[377] [216] applied to [326].
[378] [377] applied to [173].
[379] [347] applied to [378].
[380] [376] applied to [379].
[381] the constant Lean.Omega.LinearCombo.mul_eval.
[382] [381] applied to [323].
[383] [382] applied to [326].
[384] [383] applied to [173].
[385] the constant Or.
[386] the constant Lean.Omega.Coeffs.isZero.
[387] [386] applied to [139].
[388] [385] applied to [387].
[389] [386] applied to [325].
[390] [388] applied to [389].
[391] [104] applied to [390].
[392] the constant instDecidableOr.
[393] [392] applied to [387].
[394] [393] applied to [389].
[395] the constant List.decidableBAll at universe levels (0).
[396] [395] applied to [83].
[397] [359] applied to [13].
[398] [397] applied to [134].
[399] the function of one explicit argument "_a" of type [83], returning [398].
[400] [396] applied to [399].
[401] the constant Int.instDecidableEq.
[402] [401] applied to [13].
[403] [402] applied to [134].
[404] the function of one explicit argument "a" of type [83], returning [403].
[405] [400] applied to [404].
[406] [405] applied to [139].
[407] [394] applied to [406].
[408] [405] applied to [325].
[409] [407] applied to [408].
[410] [391] applied to [409].
[411] [118] applied to [390].
[412] [411] applied to [409].
[413] [106] applied to [412].
[414] [413] applied to [110].
[415] [117] applied to [414].
[416] [415] applied to [126].
[417] [410] applied to [416].
[418] [384] applied to [417].
[419] [380] applied to [418].
[420] [375] applied to [419].
[421] [343] applied to [420].
[422] [332] applied to [421].
[423] [253] applied to [265].
[424] [216] applied to [258].
[425] [424] applied to [173].
[426] [243] applied to [425].
[427] [216] applied to [262].
[428] [427] applied to [173].
[429] [426] applied to [428].
[430] [423] applied to [429].
[431] the constant Lean.Omega.LinearCombo.sub_eval.
[432] [431] applied to [258].
[433] [432] applied to [262].
[434] [433] applied to [173].
[435] [430] applied to [434].
[436] [422] applied to [435].
[437] [314] applied to [436].
[438] [293] applied to [437].
[439] [276] applied to [438].
[440] [359] applied to [248].
[441] [440] applied to [268].
[442] [117] applied to [441].
[443] [363] applied to [248].
[444] [442] applied to [443].
[445] [439] applied to [444].
[446] [271] applied to [445].
[447] [253] applied to [235].
[448] [216] applied to [229].
[449] [448] applied to [173].
[450] [243] applied to [449].
[451] [450] applied to [268].
[452] [447] applied to [451].
[453] [431] applied to [229].
[454] [453] applied to [232].
[455] [454] applied to [173].
[456] [452] applied to [455].
[457] [446] applied to [456].
[458] [255] applied to [457].
[459] [251] applied to [458].
[460] the constant Int.sub_eq_zero_of_eq.
[461] [460] applied to [246].
[462] [461] applied to [248].
[463] the constant Lean.Omega.Int.ofNat_congr.
[464] [463] applied to [245].
[465] [464] applied to [27].
[466] [465] applied to [60].
[467] [462] applied to [466].
[468] [459] applied to [467].
[469] [213] applied to [468].
[470] [209] applied to [469].
[471] the constant Lean.Omega.Constraint.addInequality_sat.
[472] [471] applied to [93].
[473] [472] applied to [207].
[474] [473] applied to [173].
[475] the constant le_of_le_of_eq at universe levels (0).
[476] [475] applied to [83].
[477] [476] applied to [134].
[478] [243] applied to [166].
[479] [306] applied to [168].
[480] [478] applied to [479].
[481] [477] applied to [480].
[482] [231] applied to [257].
[483] [226] applied to [482].
[484] [135] applied to [261].
[485] [228] applied to [484].
[486] [483] applied to [485].
[487] [216] applied to [486].
[488] [487] applied to [173].
[489] [481] applied to [488].
[490] the constant Int.instLEInt.
[491] [489] applied to [490].
[492] the constant Int.sub_nonneg_of_le.
[493] [492] applied to [166].
[494] [493] applied to [479].
[495] the constant Int.mul_ediv_self_le.
[496] [495] applied to [166].
[497] [496] applied to [99].
[498] the constant Ne at universe levels (1).
[499] [498] applied to [83].
[500] [499] applied to [99].
[501] [500] applied to [134].
[502] [104] applied to [501].
[503] the constant instDecidableNot.
[504] [360] applied to [134].
[505] [503] applied to [504].
[506] [401] applied to [99].
[507] [506] applied to [134].
[508] [505] applied to [507].
[509] [502] applied to [508].
[510] [118] applied to [501].
[511] [510] applied to [508].
[512] [106] applied to [511].
[513] [512] applied to [110].
[514] [117] applied to [513].
[515] [514] applied to [126].
[516] [509] applied to [515].
[517] [497] applied to [516].
[518] [494] applied to [517].
[519] [491] applied to [518].
[520] [215] applied to [480].
[521] [30] applied to [218].
[522] [521] applied to [218].
[523] [522] applied to [218].
[524] [34] applied to [218].
[525] the constant Lean.Omega.LinearCombo.instAdd.
[526] [524] applied to [525].
[527] [523] applied to [526].
[528] [527] applied to [258].
[529] [528] applied to [232].
[530] [216] applied to [529].
[531] [530] applied to [173].
[532] [243] applied to [531].
[533] [135] applied to [325].
[534] [228] applied to [533].
[535] [324] applied to [534].
[536] [216] applied to [535].
[537] [536] applied to [173].
[538] [532] applied to [537].
[539] [520] applied to [538].
[540] [539] applied to [488].
[541] [272] applied to [166].
[542] [541] applied to [531].
[543] [542] applied to [479].
[544] [543] applied to [537].
[545] [215] applied to [166].
[546] [30] applied to [83].
[547] [546] applied to [83].
[548] [547] applied to [83].
[549] [34] applied to [83].
[550] the constant Int.instAdd.
[551] [549] applied to [550].
[552] [548] applied to [551].
[553] [552] applied to [150].
[554] [553] applied to [248].
[555] [545] applied to [554].
[556] [555] applied to [531].
[557] the constant Int.natCast_add.
[558] [557] applied to [149].
[559] [558] applied to [27].
[560] [556] applied to [559].
[561] [215] applied to [554].
[562] [552] applied to [319].
[563] [562] applied to [268].
[564] [561] applied to [563].
[565] [564] applied to [531].
[566] the constant Lean.Omega.Int.add_congr.
[567] [566] applied to [150].
[568] [567] applied to [319].
[569] [568] applied to [248].
[570] [569] applied to [268].
[571] [570] applied to [342].
[572] [571] applied to [444].
[573] [565] applied to [572].
[574] [253] applied to [531].
[575] [552] applied to [425].
[576] [575] applied to [268].
[577] [574] applied to [576].
[578] the constant Lean.Omega.LinearCombo.add_eval.
[579] [578] applied to [258].
[580] [579] applied to [232].
[581] [580] applied to [173].
[582] [577] applied to [581].
[583] [573] applied to [582].
[584] [560] applied to [583].
[585] [544] applied to [584].
[586] [215] applied to [479].
[587] [316] applied to [21].
[588] [216] applied to [587].
[589] [588] applied to [173].
[590] [347] applied to [589].
[591] [586] applied to [590].
[592] [591] applied to [537].
[593] [356] applied to [168].
[594] [593] applied to [589].
[595] [594] applied to [365].
[596] [253] applied to [589].
[597] [596] applied to [168].
[598] the constant Lean.Omega.LinearCombo.coordinate_eval_2.
[599] [598] applied to [150].
[600] [599] applied to [162].
[601] [600] applied to [168].
[602] [601] applied to [139].
[603] [597] applied to [602].
[604] [595] applied to [603].
[605] [592] applied to [604].
[606] [253] applied to [537].
[607] [216] applied to [534].
[608] [607] applied to [173].
[609] [347] applied to [608].
[610] [606] applied to [609].
[611] [382] applied to [534].
[612] [611] applied to [173].
[613] [386] applied to [533].
[614] [388] applied to [613].
[615] [104] applied to [614].
[616] [393] applied to [613].
[617] [616] applied to [406].
[618] [405] applied to [533].
[619] [617] applied to [618].
[620] [615] applied to [619].
[621] [118] applied to [614].
[622] [621] applied to [619].
[623] [106] applied to [622].
[624] [623] applied to [110].
[625] [117] applied to [624].
[626] [625] applied to [126].
[627] [620] applied to [626].
[628] [612] applied to [627].
[629] [610] applied to [628].
[630] [605] applied to [629].
[631] [585] applied to [630].
[632] [540] applied to [631].
[633] [253] applied to [488].
[634] [216] applied to [482].
[635] [634] applied to [173].
[636] [243] applied to [635].
[637] [216] applied to [485].
[638] [637] applied to [173].
[639] [636] applied to [638].
[640] [633] applied to [639].
[641] [431] applied to [482].
[642] [641] applied to [485].
[643] [642] applied to [173].
[644] [640] applied to [643].
[645] [632] applied to [644].
[646] [519] applied to [645].
[647] [474] applied to [646].
[648] [470] applied to [647].
[649] [195] applied to [648].
[650] [184] applied to [649].
[651] the natural number literal 3.
[652] [89] applied to [651].
[653] [91] applied to [651].
[654] [652] applied to [653].
[655] [84] applied to [654].
[656] [81] applied to [655].
[657] [656] applied to [177].
[658] [185] applied to [657].
[659] [190] applied to [260].
[660] [135] applied to [659].
[661] [658] applied to [660].
[662] [661] applied to [173].
[663] [84] applied to [99].
[664] [81] applied to [663].
[665] [664] applied to [177].
[666] [200] applied to [665].
[667] [666] applied to [93].
[668] [667] applied to [203].
[669] [668] applied to [93].
[670] [137] applied to [261].
[671] [669] applied to [670].
[672] [671] applied to [173].
[673] [672] applied to [469].
[674] [471] applied to [100].
[675] [674] applied to [670].
[676] [675] applied to [173].
[677] [148] applied to [48].
[678] [243] applied to [677].
[679] [12] applied to [165].
[680] [679] applied to [21].
[681] [148] applied to [680].
[682] [552] applied to [681].
[683] [682] applied to [93].
[684] [678] applied to [683].
[685] [477] applied to [684].
[686] [228] applied to [139].
[687] [226] applied to [686].
[688] [322] applied to [207].
[689] [687] applied to [688].
[690] [216] applied to [689].
[691] [690] applied to [173].
[692] [685] applied to [691].
[693] [692] applied to [490].
[694] [492] applied to [677].
[695] [694] applied to [683].
[696] the constant Int.add_one_le_of_lt.
[697] [696] applied to [681].
[698] [697] applied to [677].
[699] the constant Lean.Omega.Int.ofNat_lt_of_lt.
[700] [699] applied to [680].
[701] [700] applied to [48].
[702] [701] applied to [13].
[703] [698] applied to [702].
[704] [695] applied to [703].
[705] [693] applied to [704].
[706] [215] applied to [684].
[707] [216] applied to [686].
[708] [707] applied to [173].
[709] [243] applied to [708].
[710] [231] applied to [207].
[711] [527] applied to [710].
[712] [711] applied to [232].
[713] [216] applied to [712].
[714] [713] applied to [173].
[715] [709] applied to [714].
[716] [706] applied to [715].
[717] [716] applied to [691].
[718] [272] applied to [677].
[719] [718] applied to [708].
[720] [719] applied to [683].
[721] [720] applied to [714].
[722] [359] applied to [677].
[723] [722] applied to [708].
[724] [117] applied to [723].
[725] [363] applied to [677].
[726] [724] applied to [725].
[727] [721] applied to [726].
[728] [215] applied to [683].
[729] [552] applied to [488].
[730] [729] applied to [268].
[731] [728] applied to [730].
[732] [731] applied to [714].
[733] [566] applied to [681].
[734] [733] applied to [488].
[735] [734] applied to [93].
[736] [735] applied to [268].
[737] [215] applied to [681].
[738] [284] applied to [166].
[739] [738] applied to [286].
[740] [737] applied to [739].
[741] [740] applied to [488].
[742] [290] applied to [165].
[743] [742] applied to [21].
[744] [741] applied to [743].
[745] [738] applied to [99].
[746] [215] applied to [745].
[747] [746] applied to [480].
[748] [747] applied to [488].
[749] [311] applied to [166].
[750] [749] applied to [99].
[751] [748] applied to [750].
[752] [751] applied to [645].
[753] [744] applied to [752].
[754] [736] applied to [753].
[755] [359] applied to [93].
[756] [755] applied to [268].
[757] [117] applied to [756].
[758] [363] applied to [93].
[759] [757] applied to [758].
[760] [754] applied to [759].
[761] [732] applied to [760].
[762] [253] applied to [714].
[763] [216] applied to [710].
[764] [763] applied to [173].
[765] [552] applied to [764].
[766] [765] applied to [268].
[767] [762] applied to [766].
[768] [578] applied to [710].
[769] [768] applied to [232].
[770] [769] applied to [173].
[771] [767] applied to [770].
[772] [761] applied to [771].
[773] [727] applied to [772].
[774] [717] applied to [773].
[775] [253] applied to [691].
[776] [216] applied to [688].
[777] [776] applied to [173].
[778] [709] applied to [777].
[779] [775] applied to [778].
[780] [431] applied to [686].
[781] [780] applied to [688].
[782] [781] applied to [173].
[783] [779] applied to [782].
[784] [774] applied to [783].
[785] [705] applied to [784].
[786] [676] applied to [785].
[787] [673] applied to [786].
[788] [662] applied to [787].
[789] [650] applied to [788].
[790] [174] applied to [789].
[791] the function of one explicit argument "h₁" of type [66], returning [790].
[792] [79] applied to [791].
[793] [84] applied to [134].
[794] [81] applied to [793].
[795] [794] applied to [95].
[796] [80] applied to [795].
[797] [107] applied to [795].
[798] [106] applied to [797].
[799] [798] applied to [110].
[800] [104] applied to [799].
[801] [113] applied to [797].
[802] [801] applied to [110].
[803] [800] applied to [802].
[804] [118] applied to [799].
[805] [804] applied to [802].
[806] [106] applied to [805].
[807] [806] applied to [110].
[808] [117] applied to [807].
[809] [808] applied to [126].
[810] [803] applied to [809].
[811] [796] applied to [810].
[812] [811] applied to [142].
[813] [812] applied to [173].
[814] [180] applied to [95].
[815] [175] applied to [814].
[816] [794] applied to [177].
[817] [815] applied to [816].
[818] [817] applied to [142].
[819] [818] applied to [173].
[820] [198] applied to [177].
[821] [185] applied to [820].
[822] [821] applied to [660].
[823] [822] applied to [173].
[824] [200] applied to [816].
[825] [824] applied to [93].
[826] [825] applied to [203].
[827] [826] applied to [93].
[828] [827] applied to [670].
[829] [828] applied to [173].
[830] [829] applied to [469].
[831] [471] applied to [134].
[832] [831] applied to [670].
[833] [832] applied to [173].
[834] [552] applied to [479].
[835] [834] applied to [99].
[836] [243] applied to [835].
[837] [552] applied to [166].
[838] [837] applied to [93].
[839] [836] applied to [838].
[840] [477] applied to [839].
[841] [322] applied to [484].
[842] [226] applied to [841].
[843] [322] applied to [257].
[844] [842] applied to [843].
[845] [216] applied to [844].
[846] [845] applied to [173].
[847] [840] applied to [846].
[848] [847] applied to [490].
[849] [492] applied to [835].
[850] [849] applied to [838].
[851] [696] applied to [166].
[852] [851] applied to [835].
[853] the constant Int.lt_mul_ediv_self_add.
[854] [853] applied to [166].
[855] [854] applied to [99].
[856] [56] applied to [83].
[857] the constant Int.instLTInt.
[858] [856] applied to [857].
[859] [858] applied to [134].
[860] [859] applied to [99].
[861] [104] applied to [860].
[862] the constant Int.decLt.
[863] [862] applied to [134].
[864] [863] applied to [99].
[865] [861] applied to [864].
[866] [118] applied to [860].
[867] [866] applied to [864].
[868] [106] applied to [867].
[869] [868] applied to [110].
[870] [117] applied to [869].
[871] [870] applied to [126].
[872] [865] applied to [871].
[873] [855] applied to [872].
[874] [852] applied to [873].
[875] [850] applied to [874].
[876] [848] applied to [875].
[877] [215] applied to [839].
[878] [527] applied to [485].
[879] [878] applied to [323].
[880] [216] applied to [879].
[881] [880] applied to [173].
[882] [243] applied to [881].
[883] [527] applied to [482].
[884] [883] applied to [232].
[885] [216] applied to [884].
[886] [885] applied to [173].
[887] [882] applied to [886].
[888] [877] applied to [887].
[889] [888] applied to [846].
[890] [272] applied to [835].
[891] [890] applied to [881].
[892] [891] applied to [838].
[893] [892] applied to [886].
[894] [215] applied to [835].
[895] [552] applied to [537].
[896] [895] applied to [346].
[897] [894] applied to [896].
[898] [897] applied to [881].
[899] [566] applied to [479].
[900] [899] applied to [537].
[901] [900] applied to [99].
[902] [901] applied to [346].
[903] [902] applied to [630].
[904] [903] applied to [365].
[905] [898] applied to [904].
[906] [253] applied to [881].
[907] [552] applied to [638].
[908] [907] applied to [346].
[909] [906] applied to [908].
[910] [578] applied to [485].
[911] [910] applied to [323].
[912] [911] applied to [173].
[913] [909] applied to [912].
[914] [905] applied to [913].
[915] [893] applied to [914].
[916] [215] applied to [838].
[917] [552] applied to [531].
[918] [917] applied to [268].
[919] [916] applied to [918].
[920] [919] applied to [886].
[921] [566] applied to [166].
[922] [921] applied to [531].
[923] [922] applied to [93].
[924] [923] applied to [268].
[925] [924] applied to [584].
[926] [925] applied to [759].
[927] [920] applied to [926].
[928] [253] applied to [886].
[929] [552] applied to [635].
[930] [929] applied to [268].
[931] [928] applied to [930].
[932] [578] applied to [482].
[933] [932] applied to [232].
[934] [933] applied to [173].
[935] [931] applied to [934].
[936] [927] applied to [935].
[937] [915] applied to [936].
[938] [889] applied to [937].
[939] [253] applied to [846].
[940] [216] applied to [841].
[941] [940] applied to [173].
[942] [243] applied to [941].
[943] [216] applied to [843].
[944] [943] applied to [173].
[945] [942] applied to [944].
[946] [939] applied to [945].
[947] [431] applied to [841].
[948] [947] applied to [843].
[949] [948] applied to [173].
[950] [946] applied to [949].
[951] [938] applied to [950].
[952] [876] applied to [951].
[953] [833] applied to [952].
[954] [830] applied to [953].
[955] [823] applied to [954].
[956] [819] applied to [955].
[957] [185] applied to [178].
[958] [957] applied to [193].
[959] [958] applied to [173].
[960] [824] applied to [94].
[961] [960] applied to [203].
[962] [961] applied to [93].
[963] [962] applied to [207].
[964] [963] applied to [173].
[965] [964] applied to [469].
[966] [831] applied to [207].
[967] [966] applied to [173].
[968] [243] applied to [681].
[969] [552] applied to [677].
[970] [969] applied to [93].
[971] [968] applied to [970].
[972] [477] applied to [971].
[973] [226] applied to [710].
[974] [973] applied to [232].
[975] [216] applied to [974].
[976] [975] applied to [173].
[977] [972] applied to [976].
[978] [977] applied to [490].
[979] [492] applied to [681].
[980] [979] applied to [970].
[981] [696] applied to [677].
[982] [981] applied to [681].
[983] [699] applied to [48].
[984] [983] applied to [680].
[985] [984] applied to [13].
[986] [982] applied to [985].
[987] [980] applied to [986].
[988] [978] applied to [987].
[989] [215] applied to [971].
[990] [243] applied to [488].
[991] [990] applied to [268].
[992] [989] applied to [991].
[993] [992] applied to [976].
[994] [272] applied to [681].
[995] [994] applied to [488].
[996] [995] applied to [970].
[997] [996] applied to [268].
[998] [997] applied to [753].
[999] [359] applied to [970].
[1000] [999] applied to [268].
[1001] [117] applied to [1000].
[1002] [363] applied to [970].
[1003] [1001] applied to [1002].
[1004] [998] applied to [1003].
[1005] [993] applied to [1004].
[1006] [253] applied to [976].
[1007] [243] applied to [764].
[1008] [1007] applied to [268].
[1009] [1006] applied to [1008].
[1010] [431] applied to [710].
[1011] [1010] applied to [232].
[1012] [1011] applied to [173].
[1013] [1009] applied to [1012].
[1014] [1005] applied to [1013].
[1015] [988] applied to [1014].
[1016] [967] applied to [1015].
[1017] [965] applied to [1016].
[1018] [959] applied to [1017].
[1019] [956] applied to [1018].
[1020] [813] applied to [1019].
[1021] the function of one explicit argument "h₂" of type [72], returning [1020].
[1022] [792] applied to [1021].
[1023] the function of one explicit argument "a._@._internal.0.Structures.2477502514._hygCtx._hyg.102" of type [50], returning [1022].
[1024] the function of one explicit argument "h" of type [28], returning [1023].
[1025] the function of one explicit argument "n" of type [1], returning [1024].
The value (proof or definition) of ev_all._proof_4 is [1025].
```

## Declaration `ev_all._proof_3`

Axioms used: Quot.sound, propext.

```text
[1] the constant Nat.
[2] the constant Eq at universe levels (1).
[3] [2] applied to [1].
[4] the constant HMod.hMod at universe levels (0, 0, 0).
[5] [4] applied to [1].
[6] [5] applied to [1].
[7] [6] applied to [1].
[8] the constant instHMod at universe levels (0).
[9] [8] applied to [1].
[10] the constant Nat.instMod.
[11] [9] applied to [10].
[12] [7] applied to [11].
[13] the variable bound 0 binders out (0 = nearest).
[14] [12] applied to [13].
[15] the constant OfNat.ofNat at universe levels (0).
[16] [15] applied to [1].
[17] the natural number literal 2.
[18] [16] applied to [17].
[19] the constant instOfNatNat.
[20] [19] applied to [17].
[21] [18] applied to [20].
[22] [14] applied to [21].
[23] [3] applied to [22].
[24] the natural number literal 0.
[25] [16] applied to [24].
[26] [19] applied to [24].
[27] [25] applied to [26].
[28] [23] applied to [27].
[29] the constant Not.
[30] the constant HAdd.hAdd at universe levels (0, 0, 0).
[31] [30] applied to [1].
[32] [31] applied to [1].
[33] [32] applied to [1].
[34] the constant instHAdd at universe levels (0).
[35] [34] applied to [1].
[36] the constant instAddNat.
[37] [35] applied to [36].
[38] [33] applied to [37].
[39] the variable bound 1 binders out (0 = nearest).
[40] [38] applied to [39].
[41] the natural number literal 1.
[42] [16] applied to [41].
[43] [19] applied to [41].
[44] [42] applied to [43].
[45] [40] applied to [44].
[46] [12] applied to [45].
[47] [46] applied to [21].
[48] [3] applied to [47].
[49] [48] applied to [44].
[50] [29] applied to [49].
[51] the constant False.
[52] for every explicit argument "a._@._internal.0.Structures.2477502514._hygCtx._hyg.98" of type [50], the type [51].
[53] for every explicit argument "h" of type [28], the type [52].
[54] for every explicit argument "n" of type [1], the type [53].
The type (statement) of ev_all._proof_3 is [54].
[55] the constant Or.elim.
[56] the constant LT.lt at universe levels (0).
[57] [56] applied to [1].
[58] the constant instLTNat.
[59] [57] applied to [58].
[60] the variable bound 2 binders out (0 = nearest).
[61] [38] applied to [60].
[62] [61] applied to [44].
[63] [12] applied to [62].
[64] [63] applied to [21].
[65] [59] applied to [64].
[66] [65] applied to [44].
[67] [55] applied to [66].
[68] the constant GT.gt at universe levels (0).
[69] [68] applied to [1].
[70] [69] applied to [58].
[71] [70] applied to [64].
[72] [71] applied to [44].
[73] [67] applied to [72].
[74] [73] applied to [51].
[75] the constant Nat.lt_or_gt_of_ne.
[76] [75] applied to [64].
[77] [76] applied to [44].
[78] [77] applied to [13].
[79] [74] applied to [78].
[80] the constant Lean.Omega.Constraint.not_sat'_of_isImpossible.
[81] the constant Lean.Omega.Constraint.mk.
[82] the constant Option.some at universe levels (0).
[83] the constant Int.
[84] [82] applied to [83].
[85] [15] applied to [83].
[86] [85] applied to [24].
[87] the constant instOfNat.
[88] [87] applied to [24].
[89] [86] applied to [88].
[90] [84] applied to [89].
[91] [81] applied to [90].
[92] the constant Neg.neg at universe levels (0).
[93] [92] applied to [83].
[94] the constant Int.instNegInt.
[95] [93] applied to [94].
[96] [85] applied to [41].
[97] [87] applied to [41].
[98] [96] applied to [97].
[99] [95] applied to [98].
[100] [84] applied to [99].
[101] [91] applied to [100].
[102] [80] applied to [101].
[103] the constant of_decide_eq_true.
[104] the constant Bool.
[105] [2] applied to [104].
[106] the constant Lean.Omega.Constraint.isImpossible.
[107] [106] applied to [101].
[108] [105] applied to [107].
[109] the constant Bool.true.
[110] [108] applied to [109].
[111] [103] applied to [110].
[112] the constant instDecidableEqBool.
[113] [112] applied to [107].
[114] [113] applied to [109].
[115] [111] applied to [114].
[116] the constant id at universe levels (0).
[117] the constant Decidable.decide.
[118] [117] applied to [110].
[119] [118] applied to [114].
[120] [105] applied to [119].
[121] [120] applied to [109].
[122] [116] applied to [121].
[123] the constant Eq.refl at universe levels (1).
[124] [123] applied to [104].
[125] [124] applied to [109].
[126] [122] applied to [125].
[127] [115] applied to [126].
[128] [102] applied to [127].
[129] the constant List.cons at universe levels (0).
[130] [129] applied to [83].
[131] [130] applied to [89].
[132] [130] applied to [98].
[133] [130] applied to [99].
[134] the constant List.nil at universe levels (0).
[135] [134] applied to [83].
[136] [133] applied to [135].
[137] [132] applied to [136].
[138] [131] applied to [137].
[139] [128] applied to [138].
[140] the constant Lean.Omega.Coeffs.ofList.
[141] the constant Nat.cast at universe levels (0).
[142] [141] applied to [83].
[143] the constant instNatCastInt.
[144] [142] applied to [143].
[145] the variable bound 3 binders out (0 = nearest).
[146] [144] applied to [145].
[147] [130] applied to [146].
[148] the constant HDiv.hDiv at universe levels (0, 0, 0).
[149] [148] applied to [83].
[150] [149] applied to [83].
[151] [150] applied to [83].
[152] the constant instHDiv at universe levels (0).
[153] [152] applied to [83].
[154] the constant Int.instDiv.
[155] [153] applied to [154].
[156] [151] applied to [155].
[157] [156] applied to [146].
[158] [85] applied to [17].
[159] [87] applied to [17].
[160] [158] applied to [159].
[161] [157] applied to [160].
[162] [130] applied to [161].
[163] [38] applied to [145].
[164] [163] applied to [44].
[165] [144] applied to [164].
[166] [156] applied to [165].
[167] [166] applied to [160].
[168] [130] applied to [167].
[169] [168] applied to [135].
[170] [162] applied to [169].
[171] [147] applied to [170].
[172] [140] applied to [171].
[173] [139] applied to [172].
[174] the constant Lean.Omega.Constraint.combine_sat'.
[175] the constant Option.none at universe levels (0).
[176] [175] applied to [83].
[177] [91] applied to [176].
[178] [174] applied to [177].
[179] [81] applied to [176].
[180] [179] applied to [100].
[181] [178] applied to [180].
[182] [181] applied to [138].
[183] [182] applied to [172].
[184] the constant Lean.Omega.tidy_sat.
[185] [81] applied to [100].
[186] [185] applied to [176].
[187] [184] applied to [186].
[188] [130] applied to [160].
[189] [95] applied to [160].
[190] [130] applied to [189].
[191] [190] applied to [135].
[192] [188] applied to [191].
[193] [131] applied to [192].
[194] [187] applied to [193].
[195] [194] applied to [172].
[196] the constant Lean.Omega.combo_sat'.
[197] [91] applied to [90].
[198] [196] applied to [197].
[199] [198] applied to [186].
[200] [199] applied to [99].
[201] [132] applied to [191].
[202] [200] applied to [201].
[203] [202] applied to [98].
[204] [131] applied to [191].
[205] [132] applied to [204].
[206] [203] applied to [205].
[207] [206] applied to [172].
[208] the constant Lean.Omega.Constraint.addEquality_sat.
[209] [208] applied to [89].
[210] [209] applied to [201].
[211] [210] applied to [172].
[212] the constant Eq.trans at universe levels (1).
[213] [212] applied to [83].
[214] the constant Lean.Omega.LinearCombo.eval.
[215] the constant HSub.hSub at universe levels (0, 0, 0).
[216] the constant Lean.Omega.LinearCombo.
[217] [215] applied to [216].
[218] [217] applied to [216].
[219] [218] applied to [216].
[220] the constant instHSub at universe levels (0).
[221] [220] applied to [216].
[222] the constant Lean.Omega.LinearCombo.instSub.
[223] [221] applied to [222].
[224] [219] applied to [223].
[225] the constant Lean.Omega.LinearCombo.mk.
[226] [225] applied to [89].
[227] [226] applied to [201].
[228] [224] applied to [227].
[229] [226] applied to [135].
[230] [228] applied to [229].
[231] [214] applied to [230].
[232] [231] applied to [172].
[233] [213] applied to [232].
[234] [215] applied to [83].
[235] [234] applied to [83].
[236] [235] applied to [83].
[237] [220] applied to [83].
[238] the constant Int.instSub.
[239] [237] applied to [238].
[240] [236] applied to [239].
[241] [12] applied to [145].
[242] [241] applied to [21].
[243] [144] applied to [242].
[244] [240] applied to [243].
[245] [144] applied to [27].
[246] [244] applied to [245].
[247] [233] applied to [246].
[248] [247] applied to [89].
[249] the constant Eq.symm at universe levels (1).
[250] [249] applied to [83].
[251] [250] applied to [246].
[252] [251] applied to [232].
[253] [213] applied to [246].
[254] [132] applied to [135].
[255] [226] applied to [254].
[256] [224] applied to [255].
[257] [188] applied to [135].
[258] [131] applied to [257].
[259] [226] applied to [258].
[260] [256] applied to [259].
[261] [214] applied to [260].
[262] [261] applied to [172].
[263] [240] applied to [262].
[264] [214] applied to [229].
[265] [264] applied to [172].
[266] [263] applied to [265].
[267] [253] applied to [266].
[268] [267] applied to [232].
[269] the constant Lean.Omega.Int.sub_congr.
[270] [269] applied to [243].
[271] [270] applied to [262].
[272] [271] applied to [245].
[273] [272] applied to [265].
[274] [213] applied to [243].
[275] [4] applied to [83].
[276] [275] applied to [83].
[277] [276] applied to [83].
[278] [8] applied to [83].
[279] the constant Int.instMod.
[280] [278] applied to [279].
[281] [277] applied to [280].
[282] [281] applied to [146].
[283] [144] applied to [21].
[284] [282] applied to [283].
[285] [274] applied to [284].
[286] [285] applied to [262].
[287] the constant Int.natCast_emod.
[288] [287] applied to [145].
[289] [288] applied to [21].
[290] [286] applied to [289].
[291] [282] applied to [160].
[292] [213] applied to [291].
[293] [240] applied to [146].
[294] the constant HMul.hMul at universe levels (0, 0, 0).
[295] [294] applied to [83].
[296] [295] applied to [83].
[297] [296] applied to [83].
[298] the constant instHMul at universe levels (0).
[299] [298] applied to [83].
[300] the constant Int.instMul.
[301] [299] applied to [300].
[302] [297] applied to [301].
[303] [302] applied to [160].
[304] [303] applied to [161].
[305] [293] applied to [304].
[306] [292] applied to [305].
[307] [306] applied to [262].
[308] the constant Int.emod_def.
[309] [308] applied to [146].
[310] [309] applied to [160].
[311] [307] applied to [310].
[312] [213] applied to [305].
[313] the constant Lean.Omega.LinearCombo.coordinate.
[314] [313] applied to [27].
[315] [214] applied to [314].
[316] [315] applied to [172].
[317] [240] applied to [316].
[318] the constant Lean.Omega.LinearCombo.mul.
[319] [225] applied to [160].
[320] [319] applied to [135].
[321] [318] applied to [320].
[322] [131] applied to [254].
[323] [226] applied to [322].
[324] [321] applied to [323].
[325] [214] applied to [324].
[326] [325] applied to [172].
[327] [317] applied to [326].
[328] [312] applied to [327].
[329] [328] applied to [262].
[330] [269] applied to [146].
[331] [330] applied to [316].
[332] [331] applied to [304].
[333] [332] applied to [326].
[334] [250] applied to [316].
[335] [334] applied to [146].
[336] the constant Lean.Omega.LinearCombo.coordinate_eval_0.
[337] [336] applied to [146].
[338] [337] applied to [170].
[339] [335] applied to [338].
[340] [333] applied to [339].
[341] [213] applied to [304].
[342] [214] applied to [320].
[343] [342] applied to [172].
[344] [302] applied to [343].
[345] [313] applied to [44].
[346] [214] applied to [345].
[347] [346] applied to [172].
[348] [344] applied to [347].
[349] [341] applied to [348].
[350] [349] applied to [326].
[351] the constant Lean.Omega.Int.mul_congr.
[352] [351] applied to [160].
[353] [352] applied to [343].
[354] [353] applied to [161].
[355] [354] applied to [347].
[356] [2] applied to [83].
[357] [356] applied to [160].
[358] [357] applied to [343].
[359] [116] applied to [358].
[360] [123] applied to [83].
[361] [360] applied to [160].
[362] [359] applied to [361].
[363] [355] applied to [362].
[364] [250] applied to [347].
[365] [364] applied to [161].
[366] the constant Lean.Omega.LinearCombo.coordinate_eval_1.
[367] [366] applied to [146].
[368] [367] applied to [161].
[369] [368] applied to [169].
[370] [365] applied to [369].
[371] [363] applied to [370].
[372] [350] applied to [371].
[373] [250] applied to [326].
[374] [214] applied to [323].
[375] [374] applied to [172].
[376] [344] applied to [375].
[377] [373] applied to [376].
[378] the constant Lean.Omega.LinearCombo.mul_eval.
[379] [378] applied to [320].
[380] [379] applied to [323].
[381] [380] applied to [172].
[382] the constant Or.
[383] the constant Lean.Omega.Coeffs.isZero.
[384] [383] applied to [135].
[385] [382] applied to [384].
[386] [383] applied to [322].
[387] [385] applied to [386].
[388] [103] applied to [387].
[389] the constant instDecidableOr.
[390] [389] applied to [384].
[391] [390] applied to [386].
[392] the constant List.decidableBAll at universe levels (0).
[393] [392] applied to [83].
[394] [356] applied to [13].
[395] [394] applied to [89].
[396] the function of one explicit argument "_a" of type [83], returning [395].
[397] [393] applied to [396].
[398] the constant Int.instDecidableEq.
[399] [398] applied to [13].
[400] [399] applied to [89].
[401] the function of one explicit argument "a" of type [83], returning [400].
[402] [397] applied to [401].
[403] [402] applied to [135].
[404] [391] applied to [403].
[405] [402] applied to [322].
[406] [404] applied to [405].
[407] [388] applied to [406].
[408] [117] applied to [387].
[409] [408] applied to [406].
[410] [105] applied to [409].
[411] [410] applied to [109].
[412] [116] applied to [411].
[413] [412] applied to [125].
[414] [407] applied to [413].
[415] [381] applied to [414].
[416] [377] applied to [415].
[417] [372] applied to [416].
[418] [340] applied to [417].
[419] [329] applied to [418].
[420] [250] applied to [262].
[421] [214] applied to [255].
[422] [421] applied to [172].
[423] [240] applied to [422].
[424] [214] applied to [259].
[425] [424] applied to [172].
[426] [423] applied to [425].
[427] [420] applied to [426].
[428] the constant Lean.Omega.LinearCombo.sub_eval.
[429] [428] applied to [255].
[430] [429] applied to [259].
[431] [430] applied to [172].
[432] [427] applied to [431].
[433] [419] applied to [432].
[434] [311] applied to [433].
[435] [290] applied to [434].
[436] [273] applied to [435].
[437] [356] applied to [245].
[438] [437] applied to [265].
[439] [116] applied to [438].
[440] [360] applied to [245].
[441] [439] applied to [440].
[442] [436] applied to [441].
[443] [268] applied to [442].
[444] [250] applied to [232].
[445] [214] applied to [227].
[446] [445] applied to [172].
[447] [240] applied to [446].
[448] [447] applied to [265].
[449] [444] applied to [448].
[450] [428] applied to [227].
[451] [450] applied to [229].
[452] [451] applied to [172].
[453] [449] applied to [452].
[454] [443] applied to [453].
[455] [252] applied to [454].
[456] [248] applied to [455].
[457] the constant Int.sub_eq_zero_of_eq.
[458] [457] applied to [243].
[459] [458] applied to [245].
[460] the constant Lean.Omega.Int.ofNat_congr.
[461] [460] applied to [242].
[462] [461] applied to [27].
[463] [462] applied to [60].
[464] [459] applied to [463].
[465] [456] applied to [464].
[466] [211] applied to [465].
[467] [207] applied to [466].
[468] the constant Lean.Omega.Constraint.addInequality_sat.
[469] [468] applied to [98].
[470] [469] applied to [205].
[471] [470] applied to [172].
[472] the constant le_of_le_of_eq at universe levels (0).
[473] [472] applied to [83].
[474] [473] applied to [89].
[475] [240] applied to [165].
[476] [303] applied to [167].
[477] [475] applied to [476].
[478] [474] applied to [477].
[479] [225] applied to [98].
[480] [479] applied to [254].
[481] [224] applied to [480].
[482] [131] applied to [258].
[483] [226] applied to [482].
[484] [481] applied to [483].
[485] [214] applied to [484].
[486] [485] applied to [172].
[487] [478] applied to [486].
[488] the constant Int.instLEInt.
[489] [487] applied to [488].
[490] the constant Int.sub_nonneg_of_le.
[491] [490] applied to [165].
[492] [491] applied to [476].
[493] the constant Int.mul_ediv_self_le.
[494] [493] applied to [165].
[495] [494] applied to [160].
[496] the constant Ne at universe levels (1).
[497] [496] applied to [83].
[498] [497] applied to [160].
[499] [498] applied to [89].
[500] [103] applied to [499].
[501] the constant instDecidableNot.
[502] [357] applied to [89].
[503] [501] applied to [502].
[504] [398] applied to [160].
[505] [504] applied to [89].
[506] [503] applied to [505].
[507] [500] applied to [506].
[508] [117] applied to [499].
[509] [508] applied to [506].
[510] [105] applied to [509].
[511] [510] applied to [109].
[512] [116] applied to [511].
[513] [512] applied to [125].
[514] [507] applied to [513].
[515] [495] applied to [514].
[516] [492] applied to [515].
[517] [489] applied to [516].
[518] [213] applied to [477].
[519] [30] applied to [216].
[520] [519] applied to [216].
[521] [520] applied to [216].
[522] [34] applied to [216].
[523] the constant Lean.Omega.LinearCombo.instAdd.
[524] [522] applied to [523].
[525] [521] applied to [524].
[526] [525] applied to [255].
[527] [479] applied to [135].
[528] [526] applied to [527].
[529] [214] applied to [528].
[530] [529] applied to [172].
[531] [240] applied to [530].
[532] [131] applied to [322].
[533] [226] applied to [532].
[534] [321] applied to [533].
[535] [214] applied to [534].
[536] [535] applied to [172].
[537] [531] applied to [536].
[538] [518] applied to [537].
[539] [538] applied to [486].
[540] [269] applied to [165].
[541] [540] applied to [530].
[542] [541] applied to [476].
[543] [542] applied to [536].
[544] [213] applied to [165].
[545] [30] applied to [83].
[546] [545] applied to [83].
[547] [546] applied to [83].
[548] [34] applied to [83].
[549] the constant Int.instAdd.
[550] [548] applied to [549].
[551] [547] applied to [550].
[552] [551] applied to [146].
[553] [144] applied to [44].
[554] [552] applied to [553].
[555] [544] applied to [554].
[556] [555] applied to [530].
[557] the constant Int.natCast_add.
[558] [557] applied to [145].
[559] [558] applied to [44].
[560] [556] applied to [559].
[561] [213] applied to [554].
[562] [551] applied to [316].
[563] [214] applied to [527].
[564] [563] applied to [172].
[565] [562] applied to [564].
[566] [561] applied to [565].
[567] [566] applied to [530].
[568] the constant Lean.Omega.Int.add_congr.
[569] [568] applied to [146].
[570] [569] applied to [316].
[571] [570] applied to [553].
[572] [571] applied to [564].
[573] [572] applied to [339].
[574] [356] applied to [553].
[575] [574] applied to [564].
[576] [116] applied to [575].
[577] [360] applied to [553].
[578] [576] applied to [577].
[579] [573] applied to [578].
[580] [567] applied to [579].
[581] [250] applied to [530].
[582] [551] applied to [422].
[583] [582] applied to [564].
[584] [581] applied to [583].
[585] the constant Lean.Omega.LinearCombo.add_eval.
[586] [585] applied to [255].
[587] [586] applied to [527].
[588] [587] applied to [172].
[589] [584] applied to [588].
[590] [580] applied to [589].
[591] [560] applied to [590].
[592] [543] applied to [591].
[593] [213] applied to [476].
[594] [313] applied to [21].
[595] [214] applied to [594].
[596] [595] applied to [172].
[597] [344] applied to [596].
[598] [593] applied to [597].
[599] [598] applied to [536].
[600] [353] applied to [167].
[601] [600] applied to [596].
[602] [601] applied to [362].
[603] [250] applied to [596].
[604] [603] applied to [167].
[605] the constant Lean.Omega.LinearCombo.coordinate_eval_2.
[606] [605] applied to [146].
[607] [606] applied to [161].
[608] [607] applied to [167].
[609] [608] applied to [135].
[610] [604] applied to [609].
[611] [602] applied to [610].
[612] [599] applied to [611].
[613] [250] applied to [536].
[614] [214] applied to [533].
[615] [614] applied to [172].
[616] [344] applied to [615].
[617] [613] applied to [616].
[618] [379] applied to [533].
[619] [618] applied to [172].
[620] [383] applied to [532].
[621] [385] applied to [620].
[622] [103] applied to [621].
[623] [390] applied to [620].
[624] [623] applied to [403].
[625] [402] applied to [532].
[626] [624] applied to [625].
[627] [622] applied to [626].
[628] [117] applied to [621].
[629] [628] applied to [626].
[630] [105] applied to [629].
[631] [630] applied to [109].
[632] [116] applied to [631].
[633] [632] applied to [125].
[634] [627] applied to [633].
[635] [619] applied to [634].
[636] [617] applied to [635].
[637] [612] applied to [636].
[638] [592] applied to [637].
[639] [539] applied to [638].
[640] [250] applied to [486].
[641] [214] applied to [480].
[642] [641] applied to [172].
[643] [240] applied to [642].
[644] [214] applied to [483].
[645] [644] applied to [172].
[646] [643] applied to [645].
[647] [640] applied to [646].
[648] [428] applied to [480].
[649] [648] applied to [483].
[650] [649] applied to [172].
[651] [647] applied to [650].
[652] [639] applied to [651].
[653] [517] applied to [652].
[654] [471] applied to [653].
[655] [467] applied to [654].
[656] [195] applied to [655].
[657] [183] applied to [656].
[658] [84] applied to [98].
[659] [81] applied to [658].
[660] [659] applied to [176].
[661] [184] applied to [660].
[662] [190] applied to [257].
[663] [131] applied to [662].
[664] [661] applied to [663].
[665] [664] applied to [172].
[666] [198] applied to [660].
[667] [666] applied to [98].
[668] [667] applied to [201].
[669] [668] applied to [98].
[670] [133] applied to [258].
[671] [669] applied to [670].
[672] [671] applied to [172].
[673] [672] applied to [466].
[674] [468] applied to [99].
[675] [674] applied to [670].
[676] [675] applied to [172].
[677] [240] applied to [553].
[678] [12] applied to [164].
[679] [678] applied to [21].
[680] [144] applied to [679].
[681] [551] applied to [680].
[682] [681] applied to [98].
[683] [677] applied to [682].
[684] [474] applied to [683].
[685] [224] applied to [527].
[686] [319] applied to [205].
[687] [685] applied to [686].
[688] [214] applied to [687].
[689] [688] applied to [172].
[690] [684] applied to [689].
[691] [690] applied to [488].
[692] [490] applied to [553].
[693] [692] applied to [682].
[694] the constant Int.add_one_le_of_lt.
[695] [694] applied to [680].
[696] [695] applied to [553].
[697] the constant Lean.Omega.Int.ofNat_lt_of_lt.
[698] [697] applied to [679].
[699] [698] applied to [44].
[700] [699] applied to [13].
[701] [696] applied to [700].
[702] [693] applied to [701].
[703] [691] applied to [702].
[704] [213] applied to [683].
[705] [240] applied to [564].
[706] [479] applied to [205].
[707] [525] applied to [706].
[708] [707] applied to [527].
[709] [214] applied to [708].
[710] [709] applied to [172].
[711] [705] applied to [710].
[712] [704] applied to [711].
[713] [712] applied to [689].
[714] [269] applied to [553].
[715] [714] applied to [564].
[716] [715] applied to [682].
[717] [716] applied to [710].
[718] [717] applied to [578].
[719] [213] applied to [682].
[720] [551] applied to [486].
[721] [720] applied to [564].
[722] [719] applied to [721].
[723] [722] applied to [710].
[724] [568] applied to [680].
[725] [724] applied to [486].
[726] [725] applied to [98].
[727] [726] applied to [564].
[728] [213] applied to [680].
[729] [281] applied to [165].
[730] [729] applied to [283].
[731] [728] applied to [730].
[732] [731] applied to [486].
[733] [287] applied to [164].
[734] [733] applied to [21].
[735] [732] applied to [734].
[736] [729] applied to [160].
[737] [213] applied to [736].
[738] [737] applied to [477].
[739] [738] applied to [486].
[740] [308] applied to [165].
[741] [740] applied to [160].
[742] [739] applied to [741].
[743] [742] applied to [652].
[744] [735] applied to [743].
[745] [727] applied to [744].
[746] [356] applied to [98].
[747] [746] applied to [564].
[748] [116] applied to [747].
[749] [360] applied to [98].
[750] [748] applied to [749].
[751] [745] applied to [750].
[752] [723] applied to [751].
[753] [250] applied to [710].
[754] [214] applied to [706].
[755] [754] applied to [172].
[756] [551] applied to [755].
[757] [756] applied to [564].
[758] [753] applied to [757].
[759] [585] applied to [706].
[760] [759] applied to [527].
[761] [760] applied to [172].
[762] [758] applied to [761].
[763] [752] applied to [762].
[764] [718] applied to [763].
[765] [713] applied to [764].
[766] [250] applied to [689].
[767] [214] applied to [686].
[768] [767] applied to [172].
[769] [705] applied to [768].
[770] [766] applied to [769].
[771] [428] applied to [527].
[772] [771] applied to [686].
[773] [772] applied to [172].
[774] [770] applied to [773].
[775] [765] applied to [774].
[776] [703] applied to [775].
[777] [676] applied to [776].
[778] [673] applied to [777].
[779] [665] applied to [778].
[780] [657] applied to [779].
[781] [173] applied to [780].
[782] the function of one explicit argument "h₁" of type [66], returning [781].
[783] [79] applied to [782].
[784] [659] applied to [90].
[785] [80] applied to [784].
[786] [106] applied to [784].
[787] [105] applied to [786].
[788] [787] applied to [109].
[789] [103] applied to [788].
[790] [112] applied to [786].
[791] [790] applied to [109].
[792] [789] applied to [791].
[793] [117] applied to [788].
[794] [793] applied to [791].
[795] [105] applied to [794].
[796] [795] applied to [109].
[797] [116] applied to [796].
[798] [797] applied to [125].
[799] [792] applied to [798].
[800] [785] applied to [799].
[801] [800] applied to [138].
[802] [801] applied to [172].
[803] [179] applied to [90].
[804] [174] applied to [803].
[805] [804] applied to [660].
[806] [805] applied to [138].
[807] [806] applied to [172].
[808] [184] applied to [177].
[809] [808] applied to [663].
[810] [809] applied to [172].
[811] [198] applied to [177].
[812] [811] applied to [98].
[813] [812] applied to [201].
[814] [813] applied to [98].
[815] [814] applied to [670].
[816] [815] applied to [172].
[817] [816] applied to [466].
[818] [468] applied to [89].
[819] [818] applied to [670].
[820] [819] applied to [172].
[821] [551] applied to [476].
[822] [821] applied to [160].
[823] [240] applied to [822].
[824] [551] applied to [165].
[825] [824] applied to [98].
[826] [823] applied to [825].
[827] [474] applied to [826].
[828] [319] applied to [482].
[829] [224] applied to [828].
[830] [319] applied to [254].
[831] [829] applied to [830].
[832] [214] applied to [831].
[833] [832] applied to [172].
[834] [827] applied to [833].
[835] [834] applied to [488].
[836] [490] applied to [822].
[837] [836] applied to [825].
[838] [694] applied to [165].
[839] [838] applied to [822].
[840] the constant Int.lt_mul_ediv_self_add.
[841] [840] applied to [165].
[842] [841] applied to [160].
[843] [56] applied to [83].
[844] the constant Int.instLTInt.
[845] [843] applied to [844].
[846] [845] applied to [89].
[847] [846] applied to [160].
[848] [103] applied to [847].
[849] the constant Int.decLt.
[850] [849] applied to [89].
[851] [850] applied to [160].
[852] [848] applied to [851].
[853] [117] applied to [847].
[854] [853] applied to [851].
[855] [105] applied to [854].
[856] [855] applied to [109].
[857] [116] applied to [856].
[858] [857] applied to [125].
[859] [852] applied to [858].
[860] [842] applied to [859].
[861] [839] applied to [860].
[862] [837] applied to [861].
[863] [835] applied to [862].
[864] [213] applied to [826].
[865] [525] applied to [483].
[866] [865] applied to [320].
[867] [214] applied to [866].
[868] [867] applied to [172].
[869] [240] applied to [868].
[870] [525] applied to [480].
[871] [870] applied to [527].
[872] [214] applied to [871].
[873] [872] applied to [172].
[874] [869] applied to [873].
[875] [864] applied to [874].
[876] [875] applied to [833].
[877] [269] applied to [822].
[878] [877] applied to [868].
[879] [878] applied to [825].
[880] [879] applied to [873].
[881] [213] applied to [822].
[882] [551] applied to [536].
[883] [882] applied to [343].
[884] [881] applied to [883].
[885] [884] applied to [868].
[886] [568] applied to [476].
[887] [886] applied to [536].
[888] [887] applied to [160].
[889] [888] applied to [343].
[890] [889] applied to [637].
[891] [890] applied to [362].
[892] [885] applied to [891].
[893] [250] applied to [868].
[894] [551] applied to [645].
[895] [894] applied to [343].
[896] [893] applied to [895].
[897] [585] applied to [483].
[898] [897] applied to [320].
[899] [898] applied to [172].
[900] [896] applied to [899].
[901] [892] applied to [900].
[902] [880] applied to [901].
[903] [213] applied to [825].
[904] [551] applied to [530].
[905] [904] applied to [564].
[906] [903] applied to [905].
[907] [906] applied to [873].
[908] [568] applied to [165].
[909] [908] applied to [530].
[910] [909] applied to [98].
[911] [910] applied to [564].
[912] [911] applied to [591].
[913] [912] applied to [750].
[914] [907] applied to [913].
[915] [250] applied to [873].
[916] [551] applied to [642].
[917] [916] applied to [564].
[918] [915] applied to [917].
[919] [585] applied to [480].
[920] [919] applied to [527].
[921] [920] applied to [172].
[922] [918] applied to [921].
[923] [914] applied to [922].
[924] [902] applied to [923].
[925] [876] applied to [924].
[926] [250] applied to [833].
[927] [214] applied to [828].
[928] [927] applied to [172].
[929] [240] applied to [928].
[930] [214] applied to [830].
[931] [930] applied to [172].
[932] [929] applied to [931].
[933] [926] applied to [932].
[934] [428] applied to [828].
[935] [934] applied to [830].
[936] [935] applied to [172].
[937] [933] applied to [936].
[938] [925] applied to [937].
[939] [863] applied to [938].
[940] [820] applied to [939].
[941] [817] applied to [940].
[942] [810] applied to [941].
[943] [807] applied to [942].
[944] [661] applied to [193].
[945] [944] applied to [172].
[946] [666] applied to [99].
[947] [946] applied to [201].
[948] [947] applied to [98].
[949] [948] applied to [205].
[950] [949] applied to [172].
[951] [950] applied to [466].
[952] [674] applied to [205].
[953] [952] applied to [172].
[954] [240] applied to [680].
[955] [551] applied to [553].
[956] [955] applied to [98].
[957] [954] applied to [956].
[958] [474] applied to [957].
[959] [224] applied to [706].
[960] [959] applied to [320].
[961] [214] applied to [960].
[962] [961] applied to [172].
[963] [958] applied to [962].
[964] [963] applied to [488].
[965] [490] applied to [680].
[966] [965] applied to [956].
[967] [694] applied to [553].
[968] [967] applied to [680].
[969] [697] applied to [44].
[970] [969] applied to [679].
[971] [970] applied to [13].
[972] [968] applied to [971].
[973] [966] applied to [972].
[974] [964] applied to [973].
[975] [213] applied to [957].
[976] [240] applied to [486].
[977] [976] applied to [343].
[978] [975] applied to [977].
[979] [978] applied to [962].
[980] [269] applied to [680].
[981] [980] applied to [486].
[982] [981] applied to [956].
[983] [982] applied to [343].
[984] [983] applied to [744].
[985] [356] applied to [956].
[986] [985] applied to [343].
[987] [116] applied to [986].
[988] [360] applied to [956].
[989] [987] applied to [988].
[990] [984] applied to [989].
[991] [979] applied to [990].
[992] [250] applied to [962].
[993] [240] applied to [755].
[994] [993] applied to [343].
[995] [992] applied to [994].
[996] [428] applied to [706].
[997] [996] applied to [320].
[998] [997] applied to [172].
[999] [995] applied to [998].
[1000] [991] applied to [999].
[1001] [974] applied to [1000].
[1002] [953] applied to [1001].
[1003] [951] applied to [1002].
[1004] [945] applied to [1003].
[1005] [943] applied to [1004].
[1006] [802] applied to [1005].
[1007] the function of one explicit argument "h₂" of type [72], returning [1006].
[1008] [783] applied to [1007].
[1009] the function of one explicit argument "a._@._internal.0.Structures.2477502514._hygCtx._hyg.98" of type [50], returning [1008].
[1010] the function of one explicit argument "h" of type [28], returning [1009].
[1011] the function of one explicit argument "n" of type [1], returning [1010].
The value (proof or definition) of ev_all._proof_3 is [1011].
```

## Declaration `ev_all.match_1`

Axioms used: none.

```text
[1] the constant Nat.
[2] the universe Sort 0.
[3] for every explicit argument "a._@._internal._hyg.0" of type [1], the type [2].
[4] the constant Unit.
[5] the variable bound 2 binders out (0 = nearest).
[6] the constant OfNat.ofNat at universe levels (0).
[7] [6] applied to [1].
[8] the natural number literal 0.
[9] [7] applied to [8].
[10] the constant instOfNatNat.
[11] [10] applied to [8].
[12] [9] applied to [11].
[13] [5] applied to [12].
[14] for every explicit argument "_" of type [4], the type [13].
[15] the variable bound 3 binders out (0 = nearest).
[16] the constant Nat.succ.
[17] the variable bound 0 binders out (0 = nearest).
[18] [16] applied to [17].
[19] [15] applied to [18].
[20] for every explicit argument "n" of type [1], the type [19].
[21] [15] applied to [5].
[22] for every explicit argument "succ" of type [20], the type [21].
[23] for every explicit argument "h_1" of type [14], the type [22].
[24] for every explicit argument "x._@.Init.Prelude.427477602._hygCtx.10.Init.Prelude.427477602._hygCtx._hyg.21" of type [1], the type [23].
[25] for every explicit argument "motive" of type [3], the type [24].
The type (statement) of ev_all.match_1 is [25].
[26] the constant Nat.casesOn at universe levels (0).
[27] the variable bound 4 binders out (0 = nearest).
[28] [27] applied to [17].
[29] the function of one explicit argument "x" of type [1], returning [28].
[30] [26] applied to [29].
[31] [30] applied to [5].
[32] the variable bound 1 binders out (0 = nearest).
[33] the constant Unit.unit.
[34] [32] applied to [33].
[35] [31] applied to [34].
[36] [32] applied to [17].
[37] the function of one explicit argument "n._@.Init.Prelude.427477602._hygCtx._hyg.38" of type [1], returning [36].
[38] [35] applied to [37].
[39] the function of one explicit argument "h_2" of type [20], returning [38].
[40] the function of one explicit argument "h_1" of type [14], returning [39].
[41] the function of one explicit argument "x._@.Init.Prelude.3978381971._hygCtx.11.Init.Prelude.3978381971._hygCtx._hyg.22" of type [1], returning [40].
[42] the function of one explicit argument "motive" of type [3], returning [41].
The value (proof or definition) of ev_all.match_1 is [42].
```

## Declaration `fib_pos._proof_1_8`

Axioms used: Quot.sound, propext.

```text
[1] the constant Nat.
[2] the constant LT.lt at universe levels (0).
[3] [2] applied to [1].
[4] the constant instLTNat.
[5] [3] applied to [4].
[6] the constant OfNat.ofNat at universe levels (0).
[7] [6] applied to [1].
[8] the natural number literal 0.
[9] [7] applied to [8].
[10] the constant instOfNatNat.
[11] [10] applied to [8].
[12] [9] applied to [11].
[13] [5] applied to [12].
[14] the constant fib.
[15] the constant HAdd.hAdd at universe levels (0, 0, 0).
[16] [15] applied to [1].
[17] [16] applied to [1].
[18] [17] applied to [1].
[19] the constant instHAdd at universe levels (0).
[20] [19] applied to [1].
[21] the constant instAddNat.
[22] [20] applied to [21].
[23] [18] applied to [22].
[24] the variable bound 0 binders out (0 = nearest).
[25] [23] applied to [24].
[26] the natural number literal 1.
[27] [7] applied to [26].
[28] [10] applied to [26].
[29] [27] applied to [28].
[30] [25] applied to [29].
[31] [14] applied to [30].
[32] [13] applied to [31].
[33] the constant Not.
[34] the variable bound 1 binders out (0 = nearest).
[35] [14] applied to [34].
[36] [23] applied to [35].
[37] [23] applied to [34].
[38] [37] applied to [29].
[39] [14] applied to [38].
[40] [36] applied to [39].
[41] [13] applied to [40].
[42] [33] applied to [41].
[43] the constant False.
[44] for every explicit argument "a._@._internal.0.Structures.4194099720._hygCtx._hyg.105" of type [42], the type [43].
[45] for every explicit argument "this" of type [32], the type [44].
[46] for every explicit argument "n" of type [1], the type [45].
The type (statement) of fib_pos._proof_1_8 is [46].
[47] the constant Lean.Omega.Constraint.not_sat'_of_isImpossible.
[48] the constant Lean.Omega.Constraint.mk.
[49] the constant Option.some at universe levels (0).
[50] the constant Int.
[51] [49] applied to [50].
[52] [6] applied to [50].
[53] [52] applied to [8].
[54] the constant instOfNat.
[55] [54] applied to [8].
[56] [53] applied to [55].
[57] [51] applied to [56].
[58] [48] applied to [57].
[59] the constant Neg.neg at universe levels (0).
[60] [59] applied to [50].
[61] the constant Int.instNegInt.
[62] [60] applied to [61].
[63] [52] applied to [26].
[64] [54] applied to [26].
[65] [63] applied to [64].
[66] [62] applied to [65].
[67] [51] applied to [66].
[68] [58] applied to [67].
[69] [47] applied to [68].
[70] the constant of_decide_eq_true.
[71] the constant Eq at universe levels (1).
[72] the constant Bool.
[73] [71] applied to [72].
[74] the constant Lean.Omega.Constraint.isImpossible.
[75] [74] applied to [68].
[76] [73] applied to [75].
[77] the constant Bool.true.
[78] [76] applied to [77].
[79] [70] applied to [78].
[80] the constant instDecidableEqBool.
[81] [80] applied to [75].
[82] [81] applied to [77].
[83] [79] applied to [82].
[84] the constant id at universe levels (0).
[85] the constant Decidable.decide.
[86] [85] applied to [78].
[87] [86] applied to [82].
[88] [73] applied to [87].
[89] [88] applied to [77].
[90] [84] applied to [89].
[91] the constant Eq.refl at universe levels (1).
[92] [91] applied to [72].
[93] [92] applied to [77].
[94] [90] applied to [93].
[95] [83] applied to [94].
[96] [69] applied to [95].
[97] the constant List.cons at universe levels (0).
[98] [97] applied to [50].
[99] [98] applied to [56].
[100] [98] applied to [65].
[101] the constant List.nil at universe levels (0).
[102] [101] applied to [50].
[103] [100] applied to [102].
[104] [99] applied to [103].
[105] [99] applied to [104].
[106] [96] applied to [105].
[107] the constant Lean.Omega.Coeffs.ofList.
[108] the constant Nat.cast at universe levels (0).
[109] [108] applied to [50].
[110] the constant instNatCastInt.
[111] [109] applied to [110].
[112] the variable bound 2 binders out (0 = nearest).
[113] [111] applied to [112].
[114] [98] applied to [113].
[115] [23] applied to [112].
[116] [115] applied to [29].
[117] [14] applied to [116].
[118] [111] applied to [117].
[119] [98] applied to [118].
[120] [14] applied to [112].
[121] [111] applied to [120].
[122] [98] applied to [121].
[123] [122] applied to [102].
[124] [119] applied to [123].
[125] [114] applied to [124].
[126] [107] applied to [125].
[127] [106] applied to [126].
[128] the constant Lean.Omega.Constraint.combine_sat'.
[129] the constant Option.none at universe levels (0).
[130] [129] applied to [50].
[131] [48] applied to [130].
[132] [131] applied to [67].
[133] [128] applied to [132].
[134] [58] applied to [130].
[135] [133] applied to [134].
[136] [135] applied to [105].
[137] [136] applied to [126].
[138] the constant Lean.Omega.tidy_sat.
[139] [51] applied to [65].
[140] [48] applied to [139].
[141] [140] applied to [130].
[142] [138] applied to [141].
[143] [98] applied to [66].
[144] [143] applied to [102].
[145] [99] applied to [144].
[146] [99] applied to [145].
[147] [142] applied to [146].
[148] [147] applied to [126].
[149] the constant Lean.Omega.combo_sat'.
[150] [149] applied to [141].
[151] [131] applied to [57].
[152] [150] applied to [151].
[153] [152] applied to [65].
[154] [153] applied to [104].
[155] [154] applied to [66].
[156] [100] applied to [103].
[157] [99] applied to [156].
[158] [155] applied to [157].
[159] [158] applied to [126].
[160] the constant Lean.Omega.Constraint.addInequality_sat.
[161] [160] applied to [66].
[162] [161] applied to [104].
[163] [162] applied to [126].
[164] the constant le_of_le_of_eq at universe levels (0).
[165] [164] applied to [50].
[166] [165] applied to [56].
[167] the constant HSub.hSub at universe levels (0, 0, 0).
[168] [167] applied to [50].
[169] [168] applied to [50].
[170] [169] applied to [50].
[171] the constant instHSub at universe levels (0).
[172] [171] applied to [50].
[173] the constant Int.instSub.
[174] [172] applied to [173].
[175] [170] applied to [174].
[176] [175] applied to [118].
[177] [15] applied to [50].
[178] [177] applied to [50].
[179] [178] applied to [50].
[180] [19] applied to [50].
[181] the constant Int.instAdd.
[182] [180] applied to [181].
[183] [179] applied to [182].
[184] [111] applied to [12].
[185] [183] applied to [184].
[186] [185] applied to [65].
[187] [176] applied to [186].
[188] [166] applied to [187].
[189] the constant Lean.Omega.LinearCombo.eval.
[190] the constant Lean.Omega.LinearCombo.
[191] [167] applied to [190].
[192] [191] applied to [190].
[193] [192] applied to [190].
[194] [171] applied to [190].
[195] the constant Lean.Omega.LinearCombo.instSub.
[196] [194] applied to [195].
[197] [193] applied to [196].
[198] the constant Lean.Omega.LinearCombo.mk.
[199] [198] applied to [56].
[200] [199] applied to [104].
[201] [197] applied to [200].
[202] [198] applied to [65].
[203] [202] applied to [102].
[204] [201] applied to [203].
[205] [189] applied to [204].
[206] [205] applied to [126].
[207] [188] applied to [206].
[208] the constant Int.instLEInt.
[209] [207] applied to [208].
[210] the constant Int.sub_nonneg_of_le.
[211] [210] applied to [118].
[212] [211] applied to [186].
[213] the constant Int.add_one_le_of_lt.
[214] [213] applied to [184].
[215] [214] applied to [118].
[216] the constant Lean.Omega.Int.ofNat_lt_of_lt.
[217] [216] applied to [12].
[218] [217] applied to [117].
[219] [218] applied to [34].
[220] [215] applied to [219].
[221] [212] applied to [220].
[222] [209] applied to [221].
[223] the constant Eq.trans at universe levels (1).
[224] [223] applied to [50].
[225] [224] applied to [187].
[226] the constant Lean.Omega.LinearCombo.coordinate.
[227] [226] applied to [29].
[228] [189] applied to [227].
[229] [228] applied to [126].
[230] [175] applied to [229].
[231] [189] applied to [203].
[232] [231] applied to [126].
[233] [230] applied to [232].
[234] [225] applied to [233].
[235] [234] applied to [206].
[236] the constant Lean.Omega.Int.sub_congr.
[237] [236] applied to [118].
[238] [237] applied to [229].
[239] [238] applied to [186].
[240] [239] applied to [232].
[241] the constant Eq.symm at universe levels (1).
[242] [241] applied to [50].
[243] [242] applied to [229].
[244] [243] applied to [118].
[245] the constant Lean.Omega.LinearCombo.coordinate_eval_1.
[246] [245] applied to [113].
[247] [246] applied to [118].
[248] [247] applied to [123].
[249] [244] applied to [248].
[250] [240] applied to [249].
[251] [71] applied to [50].
[252] [251] applied to [186].
[253] [252] applied to [232].
[254] [84] applied to [253].
[255] [91] applied to [50].
[256] [255] applied to [186].
[257] [254] applied to [256].
[258] [250] applied to [257].
[259] [235] applied to [258].
[260] [242] applied to [206].
[261] [189] applied to [200].
[262] [261] applied to [126].
[263] [175] applied to [262].
[264] [263] applied to [232].
[265] [260] applied to [264].
[266] the constant Lean.Omega.LinearCombo.sub_eval.
[267] [266] applied to [200].
[268] [267] applied to [203].
[269] [268] applied to [126].
[270] [265] applied to [269].
[271] [259] applied to [270].
[272] [222] applied to [271].
[273] [163] applied to [272].
[274] [159] applied to [273].
[275] [138] applied to [134].
[276] [143] applied to [144].
[277] [99] applied to [276].
[278] [275] applied to [277].
[279] [278] applied to [126].
[280] [160] applied to [56].
[281] [280] applied to [277].
[282] [281] applied to [126].
[283] [175] applied to [184].
[284] [23] applied to [120].
[285] [284] applied to [117].
[286] [111] applied to [285].
[287] [283] applied to [286].
[288] [166] applied to [287].
[289] [199] applied to [102].
[290] [197] applied to [289].
[291] [199] applied to [157].
[292] [290] applied to [291].
[293] [189] applied to [292].
[294] [293] applied to [126].
[295] [288] applied to [294].
[296] [295] applied to [208].
[297] [210] applied to [184].
[298] [297] applied to [286].
[299] the constant Lean.Omega.Int.ofNat_le_of_le.
[300] [299] applied to [285].
[301] [300] applied to [12].
[302] the constant Nat.le_of_not_lt.
[303] [302] applied to [12].
[304] [303] applied to [285].
[305] [304] applied to [24].
[306] [301] applied to [305].
[307] [298] applied to [306].
[308] [296] applied to [307].
[309] [224] applied to [287].
[310] [189] applied to [289].
[311] [310] applied to [126].
[312] [175] applied to [311].
[313] [15] applied to [190].
[314] [313] applied to [190].
[315] [314] applied to [190].
[316] [19] applied to [190].
[317] the constant Lean.Omega.LinearCombo.instAdd.
[318] [316] applied to [317].
[319] [315] applied to [318].
[320] [199] applied to [105].
[321] [319] applied to [320].
[322] [321] applied to [200].
[323] [189] applied to [322].
[324] [323] applied to [126].
[325] [312] applied to [324].
[326] [309] applied to [325].
[327] [326] applied to [294].
[328] [236] applied to [184].
[329] [328] applied to [311].
[330] [329] applied to [286].
[331] [330] applied to [324].
[332] [251] applied to [184].
[333] [332] applied to [311].
[334] [84] applied to [333].
[335] [255] applied to [184].
[336] [334] applied to [335].
[337] [331] applied to [336].
[338] [224] applied to [286].
[339] [183] applied to [121].
[340] [339] applied to [118].
[341] [338] applied to [340].
[342] [341] applied to [324].
[343] the constant Int.natCast_add.
[344] [343] applied to [120].
[345] [344] applied to [117].
[346] [342] applied to [345].
[347] [224] applied to [340].
[348] the natural number literal 2.
[349] [7] applied to [348].
[350] [10] applied to [348].
[351] [349] applied to [350].
[352] [226] applied to [351].
[353] [189] applied to [352].
[354] [353] applied to [126].
[355] [183] applied to [354].
[356] [355] applied to [229].
[357] [347] applied to [356].
[358] [357] applied to [324].
[359] the constant Lean.Omega.Int.add_congr.
[360] [359] applied to [121].
[361] [360] applied to [354].
[362] [361] applied to [118].
[363] [362] applied to [229].
[364] [242] applied to [354].
[365] [364] applied to [121].
[366] the constant Lean.Omega.LinearCombo.coordinate_eval_2.
[367] [366] applied to [113].
[368] [367] applied to [118].
[369] [368] applied to [121].
[370] [369] applied to [102].
[371] [365] applied to [370].
[372] [363] applied to [371].
[373] [372] applied to [249].
[374] [358] applied to [373].
[375] [242] applied to [324].
[376] [189] applied to [320].
[377] [376] applied to [126].
[378] [183] applied to [377].
[379] [378] applied to [262].
[380] [375] applied to [379].
[381] the constant Lean.Omega.LinearCombo.add_eval.
[382] [381] applied to [320].
[383] [382] applied to [200].
[384] [383] applied to [126].
[385] [380] applied to [384].
[386] [374] applied to [385].
[387] [346] applied to [386].
[388] [337] applied to [387].
[389] [327] applied to [388].
[390] [242] applied to [294].
[391] [189] applied to [291].
[392] [391] applied to [126].
[393] [312] applied to [392].
[394] [390] applied to [393].
[395] [266] applied to [289].
[396] [395] applied to [291].
[397] [396] applied to [126].
[398] [394] applied to [397].
[399] [389] applied to [398].
[400] [308] applied to [399].
[401] [282] applied to [400].
[402] [279] applied to [401].
[403] [274] applied to [402].
[404] [148] applied to [403].
[405] [137] applied to [404].
[406] [280] applied to [105].
[407] [406] applied to [126].
[408] [166] applied to [121].
[409] [408] applied to [354].
[410] [409] applied to [208].
[411] the constant Int.natCast_nonneg.
[412] [411] applied to [120].
[413] [410] applied to [412].
[414] [413] applied to [371].
[415] [407] applied to [414].
[416] [405] applied to [415].
[417] [127] applied to [416].
[418] the function of one explicit argument "a._@._internal.0.Structures.4194099720._hygCtx._hyg.105" of type [42], returning [417].
[419] the function of one explicit argument "this" of type [32], returning [418].
[420] the function of one explicit argument "n" of type [1], returning [419].
The value (proof or definition) of fib_pos._proof_1_8 is [420].
```

## Declaration `fib_pos._proof_1_3`

Axioms used: Quot.sound, propext.

```text
[1] the constant Nat.
[2] the constant Not.
[3] the constant LT.lt at universe levels (0).
[4] [3] applied to [1].
[5] the constant instLTNat.
[6] [4] applied to [5].
[7] the constant OfNat.ofNat at universe levels (0).
[8] [7] applied to [1].
[9] the natural number literal 0.
[10] [8] applied to [9].
[11] the constant instOfNatNat.
[12] [11] applied to [9].
[13] [10] applied to [12].
[14] [6] applied to [13].
[15] the constant HAdd.hAdd at universe levels (0, 0, 0).
[16] [15] applied to [1].
[17] [16] applied to [1].
[18] [17] applied to [1].
[19] the constant instHAdd at universe levels (0).
[20] [19] applied to [1].
[21] the constant instAddNat.
[22] [20] applied to [21].
[23] [18] applied to [22].
[24] the variable bound 0 binders out (0 = nearest).
[25] [23] applied to [24].
[26] the natural number literal 1.
[27] [8] applied to [26].
[28] [11] applied to [26].
[29] [27] applied to [28].
[30] [25] applied to [29].
[31] [14] applied to [30].
[32] [2] applied to [31].
[33] the constant False.
[34] for every explicit argument "a._@._internal.0.Structures.4194099720._hygCtx._hyg.101" of type [32], the type [33].
[35] for every explicit argument "n" of type [1], the type [34].
The type (statement) of fib_pos._proof_1_3 is [35].
[36] the constant Lean.Omega.Constraint.not_sat'_of_isImpossible.
[37] the constant Lean.Omega.Constraint.mk.
[38] the constant Option.some at universe levels (0).
[39] the constant Int.
[40] [38] applied to [39].
[41] [7] applied to [39].
[42] [41] applied to [9].
[43] the constant instOfNat.
[44] [43] applied to [9].
[45] [42] applied to [44].
[46] [40] applied to [45].
[47] [37] applied to [46].
[48] the constant Neg.neg at universe levels (0).
[49] [48] applied to [39].
[50] the constant Int.instNegInt.
[51] [49] applied to [50].
[52] [41] applied to [26].
[53] [43] applied to [26].
[54] [52] applied to [53].
[55] [51] applied to [54].
[56] [40] applied to [55].
[57] [47] applied to [56].
[58] [36] applied to [57].
[59] the constant of_decide_eq_true.
[60] the constant Eq at universe levels (1).
[61] the constant Bool.
[62] [60] applied to [61].
[63] the constant Lean.Omega.Constraint.isImpossible.
[64] [63] applied to [57].
[65] [62] applied to [64].
[66] the constant Bool.true.
[67] [65] applied to [66].
[68] [59] applied to [67].
[69] the constant instDecidableEqBool.
[70] [69] applied to [64].
[71] [70] applied to [66].
[72] [68] applied to [71].
[73] the constant id at universe levels (0).
[74] the constant Decidable.decide.
[75] [74] applied to [67].
[76] [75] applied to [71].
[77] [62] applied to [76].
[78] [77] applied to [66].
[79] [73] applied to [78].
[80] the constant Eq.refl at universe levels (1).
[81] [80] applied to [61].
[82] [81] applied to [66].
[83] [79] applied to [82].
[84] [72] applied to [83].
[85] [58] applied to [84].
[86] the constant List.cons at universe levels (0).
[87] [86] applied to [39].
[88] [87] applied to [54].
[89] the constant List.nil at universe levels (0).
[90] [89] applied to [39].
[91] [88] applied to [90].
[92] [85] applied to [91].
[93] the constant Lean.Omega.Coeffs.ofList.
[94] the constant Nat.cast at universe levels (0).
[95] [94] applied to [39].
[96] the constant instNatCastInt.
[97] [95] applied to [96].
[98] the variable bound 1 binders out (0 = nearest).
[99] [97] applied to [98].
[100] [87] applied to [99].
[101] [100] applied to [90].
[102] [93] applied to [101].
[103] [92] applied to [102].
[104] the constant Lean.Omega.Constraint.combine_sat'.
[105] the constant Option.none at universe levels (0).
[106] [105] applied to [39].
[107] [37] applied to [106].
[108] [107] applied to [56].
[109] [104] applied to [108].
[110] [47] applied to [106].
[111] [109] applied to [110].
[112] [111] applied to [91].
[113] [112] applied to [102].
[114] the constant Lean.Omega.tidy_sat.
[115] [40] applied to [54].
[116] [37] applied to [115].
[117] [116] applied to [106].
[118] [114] applied to [117].
[119] [87] applied to [55].
[120] [119] applied to [90].
[121] [118] applied to [120].
[122] [121] applied to [102].
[123] the constant Lean.Omega.Constraint.addInequality_sat.
[124] [123] applied to [55].
[125] [124] applied to [120].
[126] [125] applied to [102].
[127] the constant le_of_le_of_eq at universe levels (0).
[128] [127] applied to [39].
[129] [128] applied to [45].
[130] the constant HSub.hSub at universe levels (0, 0, 0).
[131] [130] applied to [39].
[132] [131] applied to [39].
[133] [132] applied to [39].
[134] the constant instHSub at universe levels (0).
[135] [134] applied to [39].
[136] the constant Int.instSub.
[137] [135] applied to [136].
[138] [133] applied to [137].
[139] [97] applied to [13].
[140] [138] applied to [139].
[141] [23] applied to [98].
[142] [141] applied to [29].
[143] [97] applied to [142].
[144] [140] applied to [143].
[145] [129] applied to [144].
[146] the constant Lean.Omega.LinearCombo.eval.
[147] the constant Lean.Omega.LinearCombo.
[148] [130] applied to [147].
[149] [148] applied to [147].
[150] [149] applied to [147].
[151] [134] applied to [147].
[152] the constant Lean.Omega.LinearCombo.instSub.
[153] [151] applied to [152].
[154] [150] applied to [153].
[155] the constant Lean.Omega.LinearCombo.mk.
[156] [155] applied to [45].
[157] [156] applied to [90].
[158] [154] applied to [157].
[159] [155] applied to [54].
[160] [159] applied to [91].
[161] [158] applied to [160].
[162] [146] applied to [161].
[163] [162] applied to [102].
[164] [145] applied to [163].
[165] the constant Int.instLEInt.
[166] [164] applied to [165].
[167] the constant Int.sub_nonneg_of_le.
[168] [167] applied to [139].
[169] [168] applied to [143].
[170] the constant Lean.Omega.Int.ofNat_le_of_le.
[171] [170] applied to [142].
[172] [171] applied to [13].
[173] the constant Nat.le_of_not_lt.
[174] [173] applied to [13].
[175] [174] applied to [142].
[176] [175] applied to [24].
[177] [172] applied to [176].
[178] [169] applied to [177].
[179] [166] applied to [178].
[180] the constant Eq.trans at universe levels (1).
[181] [180] applied to [39].
[182] [181] applied to [144].
[183] [146] applied to [157].
[184] [183] applied to [102].
[185] [138] applied to [184].
[186] [15] applied to [147].
[187] [186] applied to [147].
[188] [187] applied to [147].
[189] [19] applied to [147].
[190] the constant Lean.Omega.LinearCombo.instAdd.
[191] [189] applied to [190].
[192] [188] applied to [191].
[193] [156] applied to [91].
[194] [192] applied to [193].
[195] [159] applied to [90].
[196] [194] applied to [195].
[197] [146] applied to [196].
[198] [197] applied to [102].
[199] [185] applied to [198].
[200] [182] applied to [199].
[201] [200] applied to [163].
[202] the constant Lean.Omega.Int.sub_congr.
[203] [202] applied to [139].
[204] [203] applied to [184].
[205] [204] applied to [143].
[206] [205] applied to [198].
[207] [60] applied to [39].
[208] [207] applied to [139].
[209] [208] applied to [184].
[210] [73] applied to [209].
[211] [80] applied to [39].
[212] [211] applied to [139].
[213] [210] applied to [212].
[214] [206] applied to [213].
[215] [181] applied to [143].
[216] [15] applied to [39].
[217] [216] applied to [39].
[218] [217] applied to [39].
[219] [19] applied to [39].
[220] the constant Int.instAdd.
[221] [219] applied to [220].
[222] [218] applied to [221].
[223] [222] applied to [99].
[224] [97] applied to [29].
[225] [223] applied to [224].
[226] [215] applied to [225].
[227] [226] applied to [198].
[228] the constant Int.natCast_add.
[229] [228] applied to [98].
[230] [229] applied to [29].
[231] [227] applied to [230].
[232] [181] applied to [225].
[233] the constant Lean.Omega.LinearCombo.coordinate.
[234] [233] applied to [13].
[235] [146] applied to [234].
[236] [235] applied to [102].
[237] [222] applied to [236].
[238] [146] applied to [195].
[239] [238] applied to [102].
[240] [237] applied to [239].
[241] [232] applied to [240].
[242] [241] applied to [198].
[243] the constant Lean.Omega.Int.add_congr.
[244] [243] applied to [99].
[245] [244] applied to [236].
[246] [245] applied to [224].
[247] [246] applied to [239].
[248] the constant Eq.symm at universe levels (1).
[249] [248] applied to [39].
[250] [249] applied to [236].
[251] [250] applied to [99].
[252] the constant Lean.Omega.LinearCombo.coordinate_eval_0.
[253] [252] applied to [99].
[254] [253] applied to [90].
[255] [251] applied to [254].
[256] [247] applied to [255].
[257] [207] applied to [224].
[258] [257] applied to [239].
[259] [73] applied to [258].
[260] [211] applied to [224].
[261] [259] applied to [260].
[262] [256] applied to [261].
[263] [242] applied to [262].
[264] [249] applied to [198].
[265] [146] applied to [193].
[266] [265] applied to [102].
[267] [222] applied to [266].
[268] [267] applied to [239].
[269] [264] applied to [268].
[270] the constant Lean.Omega.LinearCombo.add_eval.
[271] [270] applied to [193].
[272] [271] applied to [195].
[273] [272] applied to [102].
[274] [269] applied to [273].
[275] [263] applied to [274].
[276] [231] applied to [275].
[277] [214] applied to [276].
[278] [201] applied to [277].
[279] [249] applied to [163].
[280] [146] applied to [160].
[281] [280] applied to [102].
[282] [185] applied to [281].
[283] [279] applied to [282].
[284] the constant Lean.Omega.LinearCombo.sub_eval.
[285] [284] applied to [157].
[286] [285] applied to [160].
[287] [286] applied to [102].
[288] [283] applied to [287].
[289] [278] applied to [288].
[290] [179] applied to [289].
[291] [126] applied to [290].
[292] [122] applied to [291].
[293] [113] applied to [292].
[294] [123] applied to [45].
[295] [294] applied to [91].
[296] [295] applied to [102].
[297] [129] applied to [99].
[298] [297] applied to [236].
[299] [298] applied to [165].
[300] the constant Int.natCast_nonneg.
[301] [300] applied to [98].
[302] [299] applied to [301].
[303] [302] applied to [255].
[304] [296] applied to [303].
[305] [293] applied to [304].
[306] [103] applied to [305].
[307] the function of one explicit argument "a._@._internal.0.Structures.4194099720._hygCtx._hyg.101" of type [32], returning [306].
[308] the function of one explicit argument "n" of type [1], returning [307].
The value (proof or definition) of fib_pos._proof_1_3 is [308].
```

## Declaration `fib_pos.match_1_1`

Axioms used: none.

```text
[1] the constant Nat.
[2] the constant LT.lt at universe levels (0).
[3] [2] applied to [1].
[4] the constant instLTNat.
[5] [3] applied to [4].
[6] the constant OfNat.ofNat at universe levels (0).
[7] [6] applied to [1].
[8] the natural number literal 0.
[9] [7] applied to [8].
[10] the constant instOfNatNat.
[11] [10] applied to [8].
[12] [9] applied to [11].
[13] [5] applied to [12].
[14] the variable bound 0 binders out (0 = nearest).
[15] [13] applied to [14].
[16] the universe Sort 0.
[17] for every explicit argument "x._@.Init.Prelude.4149619381._hygCtx.19.Init.Prelude.4149619381._hygCtx._hyg.50" of type [15], the type [16].
[18] for every explicit argument "x._@.Init.Prelude.4149619381._hygCtx.18.Init.Prelude.4149619381._hygCtx._hyg.47" of type [1], the type [17].
[19] the natural number literal 1.
[20] [7] applied to [19].
[21] [10] applied to [19].
[22] [20] applied to [21].
[23] [13] applied to [22].
[24] the variable bound 3 binders out (0 = nearest).
[25] [24] applied to [22].
[26] [25] applied to [14].
[27] for every explicit argument "x._@.Structures.4194099720._hygCtx._hyg.46" of type [23], the type [26].
[28] the constant HAdd.hAdd at universe levels (0, 0, 0).
[29] [28] applied to [1].
[30] [29] applied to [1].
[31] [30] applied to [1].
[32] the constant instHAdd at universe levels (0).
[33] [32] applied to [1].
[34] the constant instAddNat.
[35] [33] applied to [34].
[36] [31] applied to [35].
[37] [36] applied to [14].
[38] the natural number literal 2.
[39] [7] applied to [38].
[40] [10] applied to [38].
[41] [39] applied to [40].
[42] [37] applied to [41].
[43] [13] applied to [42].
[44] the variable bound 5 binders out (0 = nearest).
[45] the constant Nat.succ.
[46] the variable bound 1 binders out (0 = nearest).
[47] [45] applied to [46].
[48] [45] applied to [47].
[49] [44] applied to [48].
[50] [49] applied to [14].
[51] for every explicit argument "x._@.Structures.4194099720._hygCtx._hyg.59" of type [43], the type [50].
[52] for every explicit argument "n" of type [1], the type [51].
[53] the variable bound 4 binders out (0 = nearest).
[54] [53] applied to [24].
[55] the variable bound 2 binders out (0 = nearest).
[56] [54] applied to [55].
[57] for every explicit argument "h_2" of type [52], the type [56].
[58] for every explicit argument "h_1" of type [27], the type [57].
[59] for every explicit argument "x._@.Structures.4194099720._hygCtx.18.Structures.4194099720._hygCtx._hyg.39" of type [15], the type [58].
[60] for every explicit argument "x._@.Structures.4194099720._hygCtx.17.Structures.4194099720._hygCtx._hyg.36" of type [1], the type [59].
[61] for every explicit argument "motive" of type [18], the type [60].
The type (statement) of fib_pos.match_1_1 is [61].
[62] the constant Nat.casesOn at universe levels (0).
[63] the variable bound 6 binders out (0 = nearest).
[64] [63] applied to [46].
[65] [64] applied to [14].
[66] for every explicit argument "H" of type [15], the type [65].
[67] the function of one explicit argument "x" of type [1], returning [66].
[68] [62] applied to [67].
[69] [68] applied to [24].
[70] the constant Nat.zero.
[71] [13] applied to [70].
[72] the constant False.elim at universe levels (0).
[73] [44] applied to [70].
[74] [73] applied to [14].
[75] [72] applied to [74].
[76] the constant Nat.le.casesOn.
[77] [45] applied to [12].
[78] [76] applied to [77].
[79] the constant Nat.le.
[80] [79] applied to [77].
[81] [80] applied to [14].
[82] the constant Eq at universe levels (1).
[83] [82] applied to [1].
[84] [83] applied to [70].
[85] [84] applied to [46].
[86] the constant HEq at universe levels (0).
[87] [86] applied to [71].
[88] [87] applied to [24].
[89] [80] applied to [55].
[90] [88] applied to [89].
[91] [90] applied to [46].
[92] the constant False.
[93] for every explicit argument "h" of type [91], the type [92].
[94] for every explicit argument "h" of type [85], the type [93].
[95] the function of one explicit argument "x" of type [81], returning [94].
[96] the function of one explicit argument "a._@._internal._hyg.0" of type [1], returning [95].
[97] [78] applied to [96].
[98] [97] applied to [70].
[99] [98] applied to [14].
[100] [84] applied to [77].
[101] [87] applied to [46].
[102] [80] applied to [77].
[103] [101] applied to [102].
[104] the constant Nat.le.refl.
[105] [104] applied to [77].
[106] [103] applied to [105].
[107] for every explicit argument "h" of type [106], the type [92].
[108] [72] applied to [107].
[109] the constant noConfusion_of_Nat at universe levels (1).
[110] [109] applied to [1].
[111] the constant Nat.ctorIdx.
[112] [110] applied to [111].
[113] [112] applied to [70].
[114] [113] applied to [77].
[115] [114] applied to [14].
[116] [108] applied to [115].
[117] the function of one explicit argument "h._@.Init.Prelude.4149619381._hygCtx._hyg.144" of type [100], returning [116].
[118] [99] applied to [117].
[119] [84] applied to [47].
[120] [45] applied to [55].
[121] [80] applied to [120].
[122] [88] applied to [121].
[123] the constant Nat.le.step.
[124] [123] applied to [77].
[125] [124] applied to [55].
[126] [125] applied to [46].
[127] [122] applied to [126].
[128] for every explicit argument "h" of type [127], the type [92].
[129] [72] applied to [128].
[130] [113] applied to [120].
[131] [130] applied to [14].
[132] [129] applied to [131].
[133] the function of one explicit argument "h._@.Init.Prelude.4149619381._hygCtx._hyg.145" of type [119], returning [132].
[134] the function of one explicit argument "a._@._internal.0.Init.Prelude.4149619381._hygCtx._hyg.143" of type [81], returning [133].
[135] the function of one implicit argument "m._@.Init.Prelude.4149619381._hygCtx._hyg.142" of type [1], returning [134].
[136] [118] applied to [135].
[137] the constant Eq.refl at universe levels (1).
[138] [137] applied to [1].
[139] [138] applied to [70].
[140] [136] applied to [139].
[141] the constant HEq.refl at universe levels (0).
[142] [141] applied to [71].
[143] [142] applied to [14].
[144] [140] applied to [143].
[145] [75] applied to [144].
[146] the function of one explicit argument "x._@.Structures.4194099720._hygCtx.18.Structures.4194099720._hygCtx._hyg.39" of type [71], returning [145].
[147] [69] applied to [146].
[148] [45] applied to [14].
[149] [13] applied to [148].
[150] the variable bound 8 binders out (0 = nearest).
[151] [150] applied to [47].
[152] [151] applied to [14].
[153] for every explicit argument "x._@.Structures.4194099720._hygCtx.18.Structures.4194099720._hygCtx._hyg.39" of type [149], the type [152].
[154] the function of one explicit argument "x" of type [1], returning [153].
[155] [62] applied to [154].
[156] [155] applied to [46].
[157] [45] applied to [70].
[158] [13] applied to [157].
[159] [53] applied to [14].
[160] the function of one explicit argument "x._@.Structures.4194099720._hygCtx.18.Structures.4194099720._hygCtx._hyg.39" of type [158], returning [159].
[161] [156] applied to [160].
[162] [45] applied to [148].
[163] [13] applied to [162].
[164] [53] applied to [46].
[165] [164] applied to [14].
[166] the function of one explicit argument "x._@.Structures.4194099720._hygCtx.18.Structures.4194099720._hygCtx._hyg.39" of type [163], returning [165].
[167] the function of one explicit argument "n._@.Structures.4194099720._hygCtx._hyg.68" of type [1], returning [166].
[168] [161] applied to [167].
[169] [168] applied to [14].
[170] the function of one explicit argument "x._@.Structures.4194099720._hygCtx.18.Structures.4194099720._hygCtx._hyg.39" of type [149], returning [169].
[171] the function of one explicit argument "n._@.Structures.4194099720._hygCtx._hyg.63" of type [1], returning [170].
[172] [147] applied to [171].
[173] [172] applied to [55].
[174] the function of one explicit argument "h_2" of type [52], returning [173].
[175] the function of one explicit argument "h_1" of type [27], returning [174].
[176] the function of one explicit argument "x._@.Structures.4194099720._hygCtx.18.Structures.4194099720._hygCtx._hyg.39" of type [15], returning [175].
[177] the function of one explicit argument "x._@.Structures.4194099720._hygCtx.17.Structures.4194099720._hygCtx._hyg.36" of type [1], returning [176].
[178] the function of one explicit argument "motive" of type [18], returning [177].
The value (proof or definition) of fib_pos.match_1_1 is [178].
```

## Declaration `Pos.double._proof_1`

Axioms used: Quot.sound, propext.

```text
[1] the constant Pos.
[2] the constant GT.gt at universe levels (0).
[3] the constant Nat.
[4] [2] applied to [3].
[5] the constant instLTNat.
[6] [4] applied to [5].
[7] the constant Pos.val.
[8] the variable bound 0 binders out (0 = nearest).
[9] [7] applied to [8].
[10] [6] applied to [9].
[11] the constant OfNat.ofNat at universe levels (0).
[12] [11] applied to [3].
[13] the natural number literal 0.
[14] [12] applied to [13].
[15] the constant instOfNatNat.
[16] [15] applied to [13].
[17] [14] applied to [16].
[18] [10] applied to [17].
[19] the constant Not.
[20] the constant HMul.hMul at universe levels (0, 0, 0).
[21] [20] applied to [3].
[22] [21] applied to [3].
[23] [22] applied to [3].
[24] the constant instHMul at universe levels (0).
[25] [24] applied to [3].
[26] the constant instMulNat.
[27] [25] applied to [26].
[28] [23] applied to [27].
[29] the variable bound 1 binders out (0 = nearest).
[30] [7] applied to [29].
[31] [28] applied to [30].
[32] the natural number literal 2.
[33] [12] applied to [32].
[34] [15] applied to [32].
[35] [33] applied to [34].
[36] [31] applied to [35].
[37] [6] applied to [36].
[38] [37] applied to [17].
[39] [19] applied to [38].
[40] the constant False.
[41] for every explicit argument "a._@._internal.0.Structures.454633666._hygCtx._hyg.30" of type [39], the type [40].
[42] for every explicit argument "this" of type [18], the type [41].
[43] for every explicit argument "p" of type [1], the type [42].
The type (statement) of Pos.double._proof_1 is [43].
[44] the constant Lean.Omega.Constraint.not_sat'_of_isImpossible.
[45] the constant Lean.Omega.Constraint.mk.
[46] the constant Option.some at universe levels (0).
[47] the constant Int.
[48] [46] applied to [47].
[49] [11] applied to [47].
[50] the natural number literal 1.
[51] [49] applied to [50].
[52] the constant instOfNat.
[53] [52] applied to [50].
[54] [51] applied to [53].
[55] [48] applied to [54].
[56] [45] applied to [55].
[57] [49] applied to [13].
[58] [52] applied to [13].
[59] [57] applied to [58].
[60] [48] applied to [59].
[61] [56] applied to [60].
[62] [44] applied to [61].
[63] the constant of_decide_eq_true.
[64] the constant Eq at universe levels (1).
[65] the constant Bool.
[66] [64] applied to [65].
[67] the constant Lean.Omega.Constraint.isImpossible.
[68] [67] applied to [61].
[69] [66] applied to [68].
[70] the constant Bool.true.
[71] [69] applied to [70].
[72] [63] applied to [71].
[73] the constant instDecidableEqBool.
[74] [73] applied to [68].
[75] [74] applied to [70].
[76] [72] applied to [75].
[77] the constant id at universe levels (0).
[78] the constant Decidable.decide.
[79] [78] applied to [71].
[80] [79] applied to [75].
[81] [66] applied to [80].
[82] [81] applied to [70].
[83] [77] applied to [82].
[84] the constant Eq.refl at universe levels (1).
[85] [84] applied to [65].
[86] [85] applied to [70].
[87] [83] applied to [86].
[88] [76] applied to [87].
[89] [62] applied to [88].
[90] the constant List.cons at universe levels (0).
[91] [90] applied to [47].
[92] [91] applied to [54].
[93] the constant List.nil at universe levels (0).
[94] [93] applied to [47].
[95] [92] applied to [94].
[96] [89] applied to [95].
[97] the constant Lean.Omega.Coeffs.ofList.
[98] the constant Nat.cast at universe levels (0).
[99] [98] applied to [47].
[100] the constant instNatCastInt.
[101] [99] applied to [100].
[102] the variable bound 2 binders out (0 = nearest).
[103] [7] applied to [102].
[104] [101] applied to [103].
[105] [91] applied to [104].
[106] [105] applied to [94].
[107] [97] applied to [106].
[108] [96] applied to [107].
[109] the constant Lean.Omega.Constraint.combine_sat'.
[110] the constant Option.none at universe levels (0).
[111] [110] applied to [47].
[112] [45] applied to [111].
[113] [112] applied to [60].
[114] [109] applied to [113].
[115] [56] applied to [111].
[116] [114] applied to [115].
[117] [116] applied to [95].
[118] [117] applied to [107].
[119] the constant Lean.Omega.tidy_sat.
[120] [45] applied to [60].
[121] [120] applied to [111].
[122] [119] applied to [121].
[123] the constant Neg.neg at universe levels (0).
[124] [123] applied to [47].
[125] the constant Int.instNegInt.
[126] [124] applied to [125].
[127] [49] applied to [32].
[128] [52] applied to [32].
[129] [127] applied to [128].
[130] [126] applied to [129].
[131] [91] applied to [130].
[132] [131] applied to [94].
[133] [122] applied to [132].
[134] [133] applied to [107].
[135] the constant Lean.Omega.Constraint.addInequality_sat.
[136] [135] applied to [59].
[137] [136] applied to [132].
[138] [137] applied to [107].
[139] the constant le_of_le_of_eq at universe levels (0).
[140] [139] applied to [47].
[141] [140] applied to [59].
[142] the constant HSub.hSub at universe levels (0, 0, 0).
[143] [142] applied to [47].
[144] [143] applied to [47].
[145] [144] applied to [47].
[146] the constant instHSub at universe levels (0).
[147] [146] applied to [47].
[148] the constant Int.instSub.
[149] [147] applied to [148].
[150] [145] applied to [149].
[151] [101] applied to [17].
[152] [150] applied to [151].
[153] [28] applied to [103].
[154] [153] applied to [35].
[155] [101] applied to [154].
[156] [152] applied to [155].
[157] [141] applied to [156].
[158] the constant Lean.Omega.LinearCombo.eval.
[159] the constant Lean.Omega.LinearCombo.
[160] [142] applied to [159].
[161] [160] applied to [159].
[162] [161] applied to [159].
[163] [146] applied to [159].
[164] the constant Lean.Omega.LinearCombo.instSub.
[165] [163] applied to [164].
[166] [162] applied to [165].
[167] the constant Lean.Omega.LinearCombo.mk.
[168] [167] applied to [59].
[169] [168] applied to [94].
[170] [166] applied to [169].
[171] [91] applied to [129].
[172] [171] applied to [94].
[173] [168] applied to [172].
[174] [170] applied to [173].
[175] [158] applied to [174].
[176] [175] applied to [107].
[177] [157] applied to [176].
[178] the constant Int.instLEInt.
[179] [177] applied to [178].
[180] the constant Int.sub_nonneg_of_le.
[181] [180] applied to [151].
[182] [181] applied to [155].
[183] the constant Lean.Omega.Int.ofNat_le_of_le.
[184] [183] applied to [154].
[185] [184] applied to [17].
[186] the constant Nat.le_of_not_lt.
[187] [186] applied to [17].
[188] [187] applied to [154].
[189] [188] applied to [8].
[190] [185] applied to [189].
[191] [182] applied to [190].
[192] [179] applied to [191].
[193] the constant Eq.trans at universe levels (1).
[194] [193] applied to [47].
[195] [194] applied to [156].
[196] [158] applied to [169].
[197] [196] applied to [107].
[198] [150] applied to [197].
[199] the constant Lean.Omega.LinearCombo.mul.
[200] [168] applied to [95].
[201] [199] applied to [200].
[202] [167] applied to [129].
[203] [202] applied to [94].
[204] [201] applied to [203].
[205] [158] applied to [204].
[206] [205] applied to [107].
[207] [198] applied to [206].
[208] [195] applied to [207].
[209] [208] applied to [176].
[210] the constant Lean.Omega.Int.sub_congr.
[211] [210] applied to [151].
[212] [211] applied to [197].
[213] [212] applied to [155].
[214] [213] applied to [206].
[215] [64] applied to [47].
[216] [215] applied to [151].
[217] [216] applied to [197].
[218] [77] applied to [217].
[219] [84] applied to [47].
[220] [219] applied to [151].
[221] [218] applied to [220].
[222] [214] applied to [221].
[223] [194] applied to [155].
[224] [20] applied to [47].
[225] [224] applied to [47].
[226] [225] applied to [47].
[227] [24] applied to [47].
[228] the constant Int.instMul.
[229] [227] applied to [228].
[230] [226] applied to [229].
[231] [230] applied to [104].
[232] [101] applied to [35].
[233] [231] applied to [232].
[234] [223] applied to [233].
[235] [234] applied to [206].
[236] the constant Int.natCast_mul.
[237] [236] applied to [103].
[238] [237] applied to [35].
[239] [235] applied to [238].
[240] [194] applied to [233].
[241] the constant Lean.Omega.LinearCombo.coordinate.
[242] [241] applied to [17].
[243] [158] applied to [242].
[244] [243] applied to [107].
[245] [230] applied to [244].
[246] [158] applied to [203].
[247] [246] applied to [107].
[248] [245] applied to [247].
[249] [240] applied to [248].
[250] [249] applied to [206].
[251] the constant Lean.Omega.Int.mul_congr.
[252] [251] applied to [104].
[253] [252] applied to [244].
[254] [253] applied to [232].
[255] [254] applied to [247].
[256] the constant Eq.symm at universe levels (1).
[257] [256] applied to [47].
[258] [257] applied to [244].
[259] [258] applied to [104].
[260] the constant Lean.Omega.LinearCombo.coordinate_eval_0.
[261] [260] applied to [104].
[262] [261] applied to [94].
[263] [259] applied to [262].
[264] [255] applied to [263].
[265] [215] applied to [232].
[266] [265] applied to [247].
[267] [77] applied to [266].
[268] [219] applied to [232].
[269] [267] applied to [268].
[270] [264] applied to [269].
[271] [250] applied to [270].
[272] [257] applied to [206].
[273] [158] applied to [200].
[274] [273] applied to [107].
[275] [230] applied to [274].
[276] [275] applied to [247].
[277] [272] applied to [276].
[278] the constant Lean.Omega.LinearCombo.mul_eval.
[279] [278] applied to [200].
[280] [279] applied to [203].
[281] [280] applied to [107].
[282] the constant Or.
[283] the constant Lean.Omega.Coeffs.isZero.
[284] [283] applied to [95].
[285] [282] applied to [284].
[286] [283] applied to [94].
[287] [285] applied to [286].
[288] [63] applied to [287].
[289] the constant instDecidableOr.
[290] [289] applied to [284].
[291] [290] applied to [286].
[292] the constant List.decidableBAll at universe levels (0).
[293] [292] applied to [47].
[294] [215] applied to [8].
[295] [294] applied to [59].
[296] the function of one explicit argument "_a" of type [47], returning [295].
[297] [293] applied to [296].
[298] the constant Int.instDecidableEq.
[299] [298] applied to [8].
[300] [299] applied to [59].
[301] the function of one explicit argument "a" of type [47], returning [300].
[302] [297] applied to [301].
[303] [302] applied to [95].
[304] [291] applied to [303].
[305] [302] applied to [94].
[306] [304] applied to [305].
[307] [288] applied to [306].
[308] [78] applied to [287].
[309] [308] applied to [306].
[310] [66] applied to [309].
[311] [310] applied to [70].
[312] [77] applied to [311].
[313] [312] applied to [86].
[314] [307] applied to [313].
[315] [281] applied to [314].
[316] [277] applied to [315].
[317] [271] applied to [316].
[318] [239] applied to [317].
[319] [222] applied to [318].
[320] [209] applied to [319].
[321] [257] applied to [176].
[322] [158] applied to [173].
[323] [322] applied to [107].
[324] [198] applied to [323].
[325] [321] applied to [324].
[326] the constant Lean.Omega.LinearCombo.sub_eval.
[327] [326] applied to [169].
[328] [327] applied to [173].
[329] [328] applied to [107].
[330] [325] applied to [329].
[331] [320] applied to [330].
[332] [192] applied to [331].
[333] [138] applied to [332].
[334] [134] applied to [333].
[335] [118] applied to [334].
[336] [126] applied to [54].
[337] [135] applied to [336].
[338] [337] applied to [95].
[339] [338] applied to [107].
[340] [150] applied to [104].
[341] the constant HAdd.hAdd at universe levels (0, 0, 0).
[342] [341] applied to [47].
[343] [342] applied to [47].
[344] [343] applied to [47].
[345] the constant instHAdd at universe levels (0).
[346] [345] applied to [47].
[347] the constant Int.instAdd.
[348] [346] applied to [347].
[349] [344] applied to [348].
[350] [349] applied to [151].
[351] [350] applied to [54].
[352] [340] applied to [351].
[353] [141] applied to [352].
[354] [166] applied to [200].
[355] [167] applied to [54].
[356] [355] applied to [94].
[357] [354] applied to [356].
[358] [158] applied to [357].
[359] [358] applied to [107].
[360] [353] applied to [359].
[361] [360] applied to [178].
[362] [180] applied to [104].
[363] [362] applied to [351].
[364] the constant Int.add_one_le_of_lt.
[365] [364] applied to [151].
[366] [365] applied to [104].
[367] the constant Lean.Omega.Int.ofNat_lt_of_lt.
[368] [367] applied to [17].
[369] [368] applied to [103].
[370] [369] applied to [29].
[371] [366] applied to [370].
[372] [363] applied to [371].
[373] [361] applied to [372].
[374] [194] applied to [352].
[375] [150] applied to [244].
[376] [158] applied to [356].
[377] [376] applied to [107].
[378] [375] applied to [377].
[379] [374] applied to [378].
[380] [379] applied to [359].
[381] [210] applied to [104].
[382] [381] applied to [244].
[383] [382] applied to [351].
[384] [383] applied to [377].
[385] [384] applied to [263].
[386] [215] applied to [351].
[387] [386] applied to [377].
[388] [77] applied to [387].
[389] [219] applied to [351].
[390] [388] applied to [389].
[391] [385] applied to [390].
[392] [380] applied to [391].
[393] [257] applied to [359].
[394] [150] applied to [274].
[395] [394] applied to [377].
[396] [393] applied to [395].
[397] [326] applied to [200].
[398] [397] applied to [356].
[399] [398] applied to [107].
[400] [396] applied to [399].
[401] [392] applied to [400].
[402] [373] applied to [401].
[403] [339] applied to [402].
[404] [335] applied to [403].
[405] [108] applied to [404].
[406] the function of one explicit argument "a._@._internal.0.Structures.454633666._hygCtx._hyg.30" of type [39], returning [405].
[407] the function of one explicit argument "this" of type [18], returning [406].
[408] the function of one explicit argument "p" of type [1], returning [407].
The value (proof or definition) of Pos.double._proof_1 is [408].
```


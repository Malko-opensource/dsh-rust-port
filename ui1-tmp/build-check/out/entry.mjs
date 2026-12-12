// \0rolldown/runtime.js
var __defProp = Object.defineProperty;
var __commonJSMin = (cb, mod) => () => (mod || (cb((mod = { exports: {} }).exports, mod, mod.exports), cb = null), mod.exports);
var __exportAll = (all, flags) => {
	let target = Object.setPrototypeOf({}, null);
	for (var name in all) __defProp(target, name, {
		get: all[name],
		enumerable: true
	});
	if (!(flags & 1)) __defProp(target, Symbol.toStringTag, { value: "Module" });
	return flags & 2 ? target : Object.preventExtensions(target);
};
// ../dsh-rust-port-checks/ui1-tmp/build-check/util-time/instant.js
var import_index_umd = (/* @__PURE__ */ __commonJSMin(((exports, module, this$1) => {
	var define;
	(function(e, t) {
		"object" == typeof exports && "undefined" != typeof module ? t(exports) : "function" == typeof define && define.amd ? define(["exports"], t) : t((e = "undefined" != typeof globalThis ? globalThis : e || self).temporal = {});
	})(this$1, (function(e) {
		"use strict";
		function _arrayLikeToArray(e, t) {
			(null == t || t > e.length) && (t = e.length);
			for (var n = 0, r = Array(t); n < t; n++) r[n] = e[n];
			return r;
		}
		function _assertThisInitialized(e) {
			if (void 0 === e) throw new ReferenceError("this hasn't been initialised - super() hasn't been called");
			return e;
		}
		function _classCallCheck(e, t) {
			if (!(e instanceof t)) throw new TypeError("Cannot call a class as a function");
		}
		function _defineProperties(e, t) {
			for (var n = 0; n < t.length; n++) {
				var r = t[n];
				r.enumerable = r.enumerable || !1, r.configurable = !0, "value" in r && (r.writable = !0), Object.defineProperty(e, _toPropertyKey(r.key), r);
			}
		}
		function _createClass(e, t, n) {
			return t && _defineProperties(e.prototype, t), n && _defineProperties(e, n), Object.defineProperty(e, "prototype", { writable: !1 }), e;
		}
		function _createForOfIteratorHelper(e, t) {
			var n = "undefined" != typeof Symbol && e[Symbol.iterator] || e["@@iterator"];
			if (!n) {
				if (Array.isArray(e) || (n = _unsupportedIterableToArray(e)) || t && e && "number" == typeof e.length) {
					n && (e = n);
					var r = 0, F = function() {};
					return {
						s: F,
						n: function() {
							return r >= e.length ? { done: !0 } : {
								done: !1,
								value: e[r++]
							};
						},
						e: function(e) {
							throw e;
						},
						f: F
					};
				}
				throw new TypeError("Invalid attempt to iterate non-iterable instance.\nIn order to be iterable, non-array objects must have a [Symbol.iterator]() method.");
			}
			var a, o = !0, i = !1;
			return {
				s: function() {
					n = n.call(e);
				},
				n: function() {
					var e = n.next();
					return o = e.done, e;
				},
				e: function(e) {
					i = !0, a = e;
				},
				f: function() {
					try {
						o || null == n.return || n.return();
					} finally {
						if (i) throw a;
					}
				}
			};
		}
		function _createSuper(e) {
			var t = _isNativeReflectConstruct();
			return function() {
				var n, r = _getPrototypeOf(e);
				if (t) {
					var a = _getPrototypeOf(this).constructor;
					n = Reflect.construct(r, arguments, a);
				} else n = r.apply(this, arguments);
				return _possibleConstructorReturn(this, n);
			};
		}
		function _defineProperty(e, t, n) {
			return (t = _toPropertyKey(t)) in e ? Object.defineProperty(e, t, {
				value: n,
				enumerable: !0,
				configurable: !0,
				writable: !0
			}) : e[t] = n, e;
		}
		function _get() {
			return _get = "undefined" != typeof Reflect && Reflect.get ? Reflect.get.bind() : function(e, t, n) {
				var r = function _superPropBase(e, t) {
					for (; !{}.hasOwnProperty.call(e, t) && null !== (e = _getPrototypeOf(e)););
					return e;
				}(e, t);
				if (r) {
					var a = Object.getOwnPropertyDescriptor(r, t);
					return a.get ? a.get.call(arguments.length < 3 ? e : n) : a.value;
				}
			}, _get.apply(null, arguments);
		}
		function _getPrototypeOf(e) {
			return _getPrototypeOf = Object.setPrototypeOf ? Object.getPrototypeOf.bind() : function(e) {
				return e.__proto__ || Object.getPrototypeOf(e);
			}, _getPrototypeOf(e);
		}
		function _inherits(e, t) {
			if ("function" != typeof t && null !== t) throw new TypeError("Super expression must either be null or a function");
			e.prototype = Object.create(t && t.prototype, { constructor: {
				value: e,
				writable: !0,
				configurable: !0
			} }), Object.defineProperty(e, "prototype", { writable: !1 }), t && _setPrototypeOf(e, t);
		}
		function _isNativeReflectConstruct() {
			try {
				var e = !Boolean.prototype.valueOf.call(Reflect.construct(Boolean, [], (function() {})));
			} catch (e) {}
			return (_isNativeReflectConstruct = function() {
				return !!e;
			})();
		}
		function ownKeys(e, t) {
			var n = Object.keys(e);
			if (Object.getOwnPropertySymbols) {
				var r = Object.getOwnPropertySymbols(e);
				t && (r = r.filter((function(t) {
					return Object.getOwnPropertyDescriptor(e, t).enumerable;
				}))), n.push.apply(n, r);
			}
			return n;
		}
		function _objectSpread2(e) {
			for (var t = 1; t < arguments.length; t++) {
				var n = null != arguments[t] ? arguments[t] : {};
				t % 2 ? ownKeys(Object(n), !0).forEach((function(t) {
					_defineProperty(e, t, n[t]);
				})) : Object.getOwnPropertyDescriptors ? Object.defineProperties(e, Object.getOwnPropertyDescriptors(n)) : ownKeys(Object(n)).forEach((function(t) {
					Object.defineProperty(e, t, Object.getOwnPropertyDescriptor(n, t));
				}));
			}
			return e;
		}
		function _possibleConstructorReturn(e, t) {
			if (t && ("object" == typeof t || "function" == typeof t)) return t;
			if (void 0 !== t) throw new TypeError("Derived constructors may only return object or undefined");
			return _assertThisInitialized(e);
		}
		function _setPrototypeOf(e, t) {
			return _setPrototypeOf = Object.setPrototypeOf ? Object.setPrototypeOf.bind() : function(e, t) {
				return e.__proto__ = t, e;
			}, _setPrototypeOf(e, t);
		}
		function _slicedToArray(e, t) {
			return function _arrayWithHoles(e) {
				if (Array.isArray(e)) return e;
			}(e) || function _iterableToArrayLimit(e, t) {
				var n = null == e ? null : "undefined" != typeof Symbol && e[Symbol.iterator] || e["@@iterator"];
				if (null != n) {
					var r, a, o, i, u = [], s = !0, l = !1;
					try {
						if (o = (n = n.call(e)).next, 0 === t) {
							if (Object(n) !== n) return;
							s = !1;
						} else for (; !(s = (r = o.call(n)).done) && (u.push(r.value), u.length !== t); s = !0);
					} catch (e) {
						l = !0, a = e;
					} finally {
						try {
							if (!s && null != n.return && (i = n.return(), Object(i) !== i)) return;
						} finally {
							if (l) throw a;
						}
					}
					return u;
				}
			}(e, t) || _unsupportedIterableToArray(e, t) || function _nonIterableRest() {
				throw new TypeError("Invalid attempt to destructure non-iterable instance.\nIn order to be iterable, non-array objects must have a [Symbol.iterator]() method.");
			}();
		}
		function _toConsumableArray(e) {
			return function _arrayWithoutHoles(e) {
				if (Array.isArray(e)) return _arrayLikeToArray(e);
			}(e) || function _iterableToArray(e) {
				if ("undefined" != typeof Symbol && null != e[Symbol.iterator] || null != e["@@iterator"]) return Array.from(e);
			}(e) || _unsupportedIterableToArray(e) || function _nonIterableSpread() {
				throw new TypeError("Invalid attempt to spread non-iterable instance.\nIn order to be iterable, non-array objects must have a [Symbol.iterator]() method.");
			}();
		}
		function _toPropertyKey(e) {
			var t = function _toPrimitive(e, t) {
				if ("object" != typeof e || !e) return e;
				var n = e[Symbol.toPrimitive];
				if (void 0 !== n) {
					var r = n.call(e, t || "default");
					if ("object" != typeof r) return r;
					throw new TypeError("@@toPrimitive must return a primitive value.");
				}
				return ("string" === t ? String : Number)(e);
			}(e, "string");
			return "symbol" == typeof t ? t : t + "";
		}
		function _typeof(e) {
			return _typeof = "function" == typeof Symbol && "symbol" == typeof Symbol.iterator ? function(e) {
				return typeof e;
			} : function(e) {
				return e && "function" == typeof Symbol && e.constructor === Symbol && e !== Symbol.prototype ? "symbol" : typeof e;
			}, _typeof(e);
		}
		function _unsupportedIterableToArray(e, t) {
			if (e) {
				if ("string" == typeof e) return _arrayLikeToArray(e, t);
				var n = {}.toString.call(e).slice(8, -1);
				return "Object" === n && e.constructor && (n = e.constructor.name), "Map" === n || "Set" === n ? Array.from(e) : "Arguments" === n || /^(?:Ui|I)nt(?:8|16|32)(?:Clamped)?Array$/.test(n) ? _arrayLikeToArray(e, t) : void 0;
			}
		}
		function _wrapNativeSuper(e) {
			var t = "function" == typeof Map ? /* @__PURE__ */ new Map() : void 0;
			return _wrapNativeSuper = function(e) {
				if (null === e || !function _isNativeFunction(e) {
					try {
						return -1 !== Function.toString.call(e).indexOf("[native code]");
					} catch (t) {
						return "function" == typeof e;
					}
				}(e)) return e;
				if ("function" != typeof e) throw new TypeError("Super expression must either be null or a function");
				if (void 0 !== t) {
					if (t.has(e)) return t.get(e);
					t.set(e, Wrapper);
				}
				function Wrapper() {
					return function _construct(e, t, n) {
						if (_isNativeReflectConstruct()) return Reflect.construct.apply(null, arguments);
						var r = [null];
						r.push.apply(r, t);
						var a = new (e.bind.apply(e, r))();
						return n && _setPrototypeOf(a, n.prototype), a;
					}(e, arguments, _getPrototypeOf(this).constructor);
				}
				return Wrapper.prototype = Object.create(e.prototype, { constructor: {
					value: Wrapper,
					enumerable: !1,
					writable: !0,
					configurable: !0
				} }), _setPrototypeOf(Wrapper, e);
			}, _wrapNativeSuper(e);
		}
		var t = function(e) {
			_inherits(JSBI, e);
			var t = _createSuper(JSBI);
			function JSBI(e, n) {
				var r;
				if (_classCallCheck(this, JSBI), (r = t.call(this, e)).sign = n, Object.setPrototypeOf(_assertThisInitialized(r), JSBI.prototype), e > JSBI.__kMaxLength) throw new RangeError("Maximum BigInt size exceeded");
				return _possibleConstructorReturn(r);
			}
			return _createClass(JSBI, [
				{
					key: "toDebugString",
					value: function toDebugString() {
						var e, t = ["BigInt["], n = _createForOfIteratorHelper(this);
						try {
							for (n.s(); !(e = n.n()).done;) {
								var r = e.value;
								t.push((r ? (r >>> 0).toString(16) : r) + ", ");
							}
						} catch (e) {
							n.e(e);
						} finally {
							n.f();
						}
						return t.push("]"), t.join("");
					}
				},
				{
					key: "toString",
					value: function toString() {
						var e = arguments.length > 0 && void 0 !== arguments[0] ? arguments[0] : 10;
						if (2 > e || 36 < e) throw new RangeError("toString() radix argument must be between 2 and 36");
						return 0 === this.length ? "0" : 0 == (e & e - 1) ? JSBI.__toStringBasePowerOfTwo(this, e) : JSBI.__toStringGeneric(this, e, !1);
					}
				},
				{
					key: "valueOf",
					value: function valueOf() {
						throw new Error("Convert JSBI instances to native numbers using `toNumber`.");
					}
				},
				{
					key: "__copy",
					value: function __copy() {
						for (var e = new JSBI(this.length, this.sign), t = 0; t < this.length; t++) e[t] = this[t];
						return e;
					}
				},
				{
					key: "__trim",
					value: function __trim() {
						for (var e = this.length, t = this[e - 1]; 0 === t;) t = this[--e - 1], this.pop();
						return 0 === e && (this.sign = !1), this;
					}
				},
				{
					key: "__initializeDigits",
					value: function __initializeDigits() {
						for (var e = 0; e < this.length; e++) this[e] = 0;
					}
				},
				{
					key: "__clzmsd",
					value: function __clzmsd() {
						return JSBI.__clz30(this.__digit(this.length - 1));
					}
				},
				{
					key: "__inplaceMultiplyAdd",
					value: function __inplaceMultiplyAdd(e, t, n) {
						n > this.length && (n = this.length);
						for (var r = 32767 & e, a = e >>> 15, o = 0, i = t, u = 0; u < n; u++) {
							var s = this.__digit(u), l = 32767 & s, c = s >>> 15, d = JSBI.__imul(l, r), m = JSBI.__imul(l, a), h = JSBI.__imul(c, r), f = i + d + o;
							o = f >>> 30, f &= 0x3fffffff, o += (f += ((32767 & m) << 15) + ((32767 & h) << 15)) >>> 30, i = JSBI.__imul(c, a) + (m >>> 15) + (h >>> 15), this.__setDigit(u, 0x3fffffff & f);
						}
						if (0 != o || 0 !== i) throw new Error("implementation bug");
					}
				},
				{
					key: "__inplaceAdd",
					value: function __inplaceAdd(e, t, n) {
						for (var r = 0, a = 0; a < n; a++) {
							var o = this.__halfDigit(t + a) + e.__halfDigit(a) + r;
							r = o >>> 15, this.__setHalfDigit(t + a, 32767 & o);
						}
						return r;
					}
				},
				{
					key: "__inplaceSub",
					value: function __inplaceSub(e, t, n) {
						var r = 0;
						if (1 & t) {
							t >>= 1;
							for (var a = this.__digit(t), o = 32767 & a, i = 0; i < n - 1 >>> 1; i++) {
								var u = e.__digit(i), s = (a >>> 15) - (32767 & u) - r;
								r = 1 & s >>> 15, this.__setDigit(t + i, (32767 & s) << 15 | 32767 & o), r = 1 & (o = (32767 & (a = this.__digit(t + i + 1))) - (u >>> 15) - r) >>> 15;
							}
							var l = e.__digit(i), c = (a >>> 15) - (32767 & l) - r;
							if (r = 1 & c >>> 15, this.__setDigit(t + i, (32767 & c) << 15 | 32767 & o), t + i + 1 >= this.length) throw new RangeError("out of bounds");
							0 == (1 & n) && (r = 1 & (o = (32767 & (a = this.__digit(t + i + 1))) - (l >>> 15) - r) >>> 15, this.__setDigit(t + e.length, 0x3fff8000 & a | 32767 & o));
						} else {
							t >>= 1;
							for (var d = 0; d < e.length - 1; d++) {
								var m = this.__digit(t + d), h = e.__digit(d), f = (32767 & m) - (32767 & h) - r, p = (m >>> 15) - (h >>> 15) - (r = 1 & f >>> 15);
								r = 1 & p >>> 15, this.__setDigit(t + d, (32767 & p) << 15 | 32767 & f);
							}
							var v = this.__digit(t + d), D = e.__digit(d), g = (32767 & v) - (32767 & D) - r;
							r = 1 & g >>> 15;
							var y = 0;
							0 == (1 & n) && (r = 1 & (y = (v >>> 15) - (D >>> 15) - r) >>> 15), this.__setDigit(t + d, (32767 & y) << 15 | 32767 & g);
						}
						return r;
					}
				},
				{
					key: "__inplaceRightShift",
					value: function __inplaceRightShift(e) {
						if (0 !== e) {
							for (var t = this.__digit(0) >>> e, n = this.length - 1, r = 0; r < n; r++) {
								var a = this.__digit(r + 1);
								this.__setDigit(r, 0x3fffffff & a << 30 - e | t), t = a >>> e;
							}
							this.__setDigit(n, t);
						}
					}
				},
				{
					key: "__digit",
					value: function __digit(e) {
						return this[e];
					}
				},
				{
					key: "__unsignedDigit",
					value: function __unsignedDigit(e) {
						return this[e] >>> 0;
					}
				},
				{
					key: "__setDigit",
					value: function __setDigit(e, t) {
						this[e] = 0 | t;
					}
				},
				{
					key: "__setDigitGrow",
					value: function __setDigitGrow(e, t) {
						this[e] = 0 | t;
					}
				},
				{
					key: "__halfDigitLength",
					value: function __halfDigitLength() {
						var e = this.length;
						return 32767 >= this.__unsignedDigit(e - 1) ? 2 * e - 1 : 2 * e;
					}
				},
				{
					key: "__halfDigit",
					value: function __halfDigit(e) {
						return 32767 & this[e >>> 1] >>> 15 * (1 & e);
					}
				},
				{
					key: "__setHalfDigit",
					value: function __setHalfDigit(e, t) {
						var n = e >>> 1, r = this.__digit(n), a = 1 & e ? 32767 & r | t << 15 : 0x3fff8000 & r | 32767 & t;
						this.__setDigit(n, a);
					}
				}
			], [
				{
					key: "BigInt",
					value: function BigInt(e) {
						var t = Math.floor, n = Number.isFinite;
						if ("number" == typeof e) {
							if (0 === e) return JSBI.__zero();
							if (JSBI.__isOneDigitInt(e)) return 0 > e ? JSBI.__oneDigit(-e, !0) : JSBI.__oneDigit(e, !1);
							if (!n(e) || t(e) !== e) throw new RangeError("The number " + e + " cannot be converted to BigInt because it is not an integer");
							return JSBI.__fromDouble(e);
						}
						if ("string" == typeof e) {
							var r = JSBI.__fromString(e);
							if (null === r) throw new SyntaxError("Cannot convert " + e + " to a BigInt");
							return r;
						}
						if ("boolean" == typeof e) return !0 === e ? JSBI.__oneDigit(1, !1) : JSBI.__zero();
						if ("object" == _typeof(e)) {
							if (e.constructor === JSBI) return e;
							var a = JSBI.__toPrimitive(e);
							return JSBI.BigInt(a);
						}
						throw new TypeError("Cannot convert " + e + " to a BigInt");
					}
				},
				{
					key: "toNumber",
					value: function toNumber(e) {
						var t = e.length;
						if (0 === t) return 0;
						if (1 === t) {
							var n = e.__unsignedDigit(0);
							return e.sign ? -n : n;
						}
						var r = e.__digit(t - 1), a = JSBI.__clz30(r), o = 30 * t - a;
						if (1024 < o) return e.sign ? -1 / 0 : 1 / 0;
						var i = o - 1, u = r, s = t - 1, l = a + 3, c = 32 === l ? 0 : u << l;
						c >>>= 12;
						var d = l - 12, m = 12 <= l ? 0 : u << 20 + l, h = 20 + l;
						for (0 < d && 0 < s && (s--, c |= (u = e.__digit(s)) >>> 30 - d, m = u << d + 2, h = d + 2); 0 < h && 0 < s;) s--, u = e.__digit(s), m |= 30 <= h ? u << h - 30 : u >>> 30 - h, h -= 30;
						var f = JSBI.__decideRounding(e, h, s, u);
						if ((1 === f || 0 === f && 1 == (1 & m)) && 0 == (m = m + 1 >>> 0) && 0 != ++c >>> 20 && (c = 0, 1023 < ++i)) return e.sign ? -1 / 0 : 1 / 0;
						var p = e.sign ? -0x80000000 : 0;
						return i = i + 1023 << 20, JSBI.__kBitConversionInts[1] = p | i | c, JSBI.__kBitConversionInts[0] = m, JSBI.__kBitConversionDouble[0];
					}
				},
				{
					key: "unaryMinus",
					value: function unaryMinus(e) {
						if (0 === e.length) return e;
						var t = e.__copy();
						return t.sign = !e.sign, t;
					}
				},
				{
					key: "bitwiseNot",
					value: function bitwiseNot(e) {
						return e.sign ? JSBI.__absoluteSubOne(e).__trim() : JSBI.__absoluteAddOne(e, !0);
					}
				},
				{
					key: "exponentiate",
					value: function exponentiate(e, t) {
						if (t.sign) throw new RangeError("Exponent must be positive");
						if (0 === t.length) return JSBI.__oneDigit(1, !1);
						if (0 === e.length) return e;
						if (1 === e.length && 1 === e.__digit(0)) return e.sign && 0 == (1 & t.__digit(0)) ? JSBI.unaryMinus(e) : e;
						if (1 < t.length) throw new RangeError("BigInt too big");
						var n = t.__unsignedDigit(0);
						if (1 === n) return e;
						if (n >= JSBI.__kMaxLengthBits) throw new RangeError("BigInt too big");
						if (1 === e.length && 2 === e.__digit(0)) {
							var r = 1 + (0 | n / 30), a = new JSBI(r, e.sign && 0 != (1 & n));
							a.__initializeDigits();
							var o = 1 << n % 30;
							return a.__setDigit(r - 1, o), a;
						}
						var i = null, u = e;
						for (0 != (1 & n) && (i = e), n >>= 1; 0 !== n; n >>= 1) u = JSBI.multiply(u, u), 0 != (1 & n) && (i = null === i ? u : JSBI.multiply(i, u));
						return i;
					}
				},
				{
					key: "multiply",
					value: function multiply(e, t) {
						if (0 === e.length) return e;
						if (0 === t.length) return t;
						var n = e.length + t.length;
						30 <= e.__clzmsd() + t.__clzmsd() && n--;
						var r = new JSBI(n, e.sign !== t.sign);
						r.__initializeDigits();
						for (var a = 0; a < e.length; a++) JSBI.__multiplyAccumulate(t, e.__digit(a), r, a);
						return r.__trim();
					}
				},
				{
					key: "divide",
					value: function divide(e, t) {
						if (0 === t.length) throw new RangeError("Division by zero");
						if (0 > JSBI.__absoluteCompare(e, t)) return JSBI.__zero();
						var n, r = e.sign !== t.sign, a = t.__unsignedDigit(0);
						if (1 === t.length && 32767 >= a) {
							if (1 === a) return r === e.sign ? e : JSBI.unaryMinus(e);
							n = JSBI.__absoluteDivSmall(e, a, null);
						} else n = JSBI.__absoluteDivLarge(e, t, !0, !1);
						return n.sign = r, n.__trim();
					}
				},
				{
					key: "remainder",
					value: function remainder(e, t) {
						if (0 === t.length) throw new RangeError("Division by zero");
						if (0 > JSBI.__absoluteCompare(e, t)) return e;
						var n = t.__unsignedDigit(0);
						if (1 === t.length && 32767 >= n) {
							if (1 === n) return JSBI.__zero();
							var r = JSBI.__absoluteModSmall(e, n);
							return 0 === r ? JSBI.__zero() : JSBI.__oneDigit(r, e.sign);
						}
						var a = JSBI.__absoluteDivLarge(e, t, !1, !0);
						return a.sign = e.sign, a.__trim();
					}
				},
				{
					key: "add",
					value: function add(e, t) {
						var n = e.sign;
						return n === t.sign ? JSBI.__absoluteAdd(e, t, n) : 0 <= JSBI.__absoluteCompare(e, t) ? JSBI.__absoluteSub(e, t, n) : JSBI.__absoluteSub(t, e, !n);
					}
				},
				{
					key: "subtract",
					value: function subtract(e, t) {
						var n = e.sign;
						return n === t.sign ? 0 <= JSBI.__absoluteCompare(e, t) ? JSBI.__absoluteSub(e, t, n) : JSBI.__absoluteSub(t, e, !n) : JSBI.__absoluteAdd(e, t, n);
					}
				},
				{
					key: "leftShift",
					value: function leftShift(e, t) {
						return 0 === t.length || 0 === e.length ? e : t.sign ? JSBI.__rightShiftByAbsolute(e, t) : JSBI.__leftShiftByAbsolute(e, t);
					}
				},
				{
					key: "signedRightShift",
					value: function signedRightShift(e, t) {
						return 0 === t.length || 0 === e.length ? e : t.sign ? JSBI.__leftShiftByAbsolute(e, t) : JSBI.__rightShiftByAbsolute(e, t);
					}
				},
				{
					key: "unsignedRightShift",
					value: function unsignedRightShift() {
						throw new TypeError("BigInts have no unsigned right shift; use >> instead");
					}
				},
				{
					key: "lessThan",
					value: function lessThan(e, t) {
						return 0 > JSBI.__compareToBigInt(e, t);
					}
				},
				{
					key: "lessThanOrEqual",
					value: function lessThanOrEqual(e, t) {
						return 0 >= JSBI.__compareToBigInt(e, t);
					}
				},
				{
					key: "greaterThan",
					value: function greaterThan(e, t) {
						return 0 < JSBI.__compareToBigInt(e, t);
					}
				},
				{
					key: "greaterThanOrEqual",
					value: function greaterThanOrEqual(e, t) {
						return 0 <= JSBI.__compareToBigInt(e, t);
					}
				},
				{
					key: "equal",
					value: function equal(e, t) {
						if (e.sign !== t.sign) return !1;
						if (e.length !== t.length) return !1;
						for (var n = 0; n < e.length; n++) if (e.__digit(n) !== t.__digit(n)) return !1;
						return !0;
					}
				},
				{
					key: "notEqual",
					value: function notEqual(e, t) {
						return !JSBI.equal(e, t);
					}
				},
				{
					key: "bitwiseAnd",
					value: function bitwiseAnd(e, t) {
						var n, r = Math.max;
						if (!e.sign && !t.sign) return JSBI.__absoluteAnd(e, t).__trim();
						if (e.sign && t.sign) {
							var a = r(e.length, t.length) + 1, o = JSBI.__absoluteSubOne(e, a), i = JSBI.__absoluteSubOne(t);
							return o = JSBI.__absoluteOr(o, i, o), JSBI.__absoluteAddOne(o, !0, o).__trim();
						}
						return e.sign && (e = (n = [t, e])[0], t = n[1]), JSBI.__absoluteAndNot(e, JSBI.__absoluteSubOne(t)).__trim();
					}
				},
				{
					key: "bitwiseXor",
					value: function bitwiseXor(e, t) {
						var n, r = Math.max;
						if (!e.sign && !t.sign) return JSBI.__absoluteXor(e, t).__trim();
						if (e.sign && t.sign) {
							var a = r(e.length, t.length), o = JSBI.__absoluteSubOne(e, a), i = JSBI.__absoluteSubOne(t);
							return JSBI.__absoluteXor(o, i, o).__trim();
						}
						var u = r(e.length, t.length) + 1;
						e.sign && (e = (n = [t, e])[0], t = n[1]);
						var s = JSBI.__absoluteSubOne(t, u);
						return s = JSBI.__absoluteXor(s, e, s), JSBI.__absoluteAddOne(s, !0, s).__trim();
					}
				},
				{
					key: "bitwiseOr",
					value: function bitwiseOr(e, t) {
						var n, r = (0, Math.max)(e.length, t.length);
						if (!e.sign && !t.sign) return JSBI.__absoluteOr(e, t).__trim();
						if (e.sign && t.sign) {
							var a = JSBI.__absoluteSubOne(e, r), o = JSBI.__absoluteSubOne(t);
							return a = JSBI.__absoluteAnd(a, o, a), JSBI.__absoluteAddOne(a, !0, a).__trim();
						}
						e.sign && (e = (n = [t, e])[0], t = n[1]);
						var i = JSBI.__absoluteSubOne(t, r);
						return i = JSBI.__absoluteAndNot(i, e, i), JSBI.__absoluteAddOne(i, !0, i).__trim();
					}
				},
				{
					key: "asIntN",
					value: function asIntN(e, t) {
						var n = Math.floor;
						if (0 === t.length) return t;
						if (0 > (e = n(e))) throw new RangeError("Invalid value: not (convertible to) a safe integer");
						if (0 === e) return JSBI.__zero();
						if (e >= JSBI.__kMaxLengthBits) return t;
						var r = 0 | (e + 29) / 30;
						if (t.length < r) return t;
						var a = t.__unsignedDigit(r - 1), o = 1 << (e - 1) % 30;
						if (t.length === r && a < o) return t;
						if ((a & o) !== o) return JSBI.__truncateToNBits(e, t);
						if (!t.sign) return JSBI.__truncateAndSubFromPowerOfTwo(e, t, !0);
						if (0 == (a & o - 1)) {
							for (var i = r - 2; 0 <= i; i--) if (0 !== t.__digit(i)) return JSBI.__truncateAndSubFromPowerOfTwo(e, t, !1);
							return t.length === r && a === o ? t : JSBI.__truncateToNBits(e, t);
						}
						return JSBI.__truncateAndSubFromPowerOfTwo(e, t, !1);
					}
				},
				{
					key: "asUintN",
					value: function asUintN(e, t) {
						var n = Math.floor;
						if (0 === t.length) return t;
						if (0 > (e = n(e))) throw new RangeError("Invalid value: not (convertible to) a safe integer");
						if (0 === e) return JSBI.__zero();
						if (t.sign) {
							if (e > JSBI.__kMaxLengthBits) throw new RangeError("BigInt too big");
							return JSBI.__truncateAndSubFromPowerOfTwo(e, t, !1);
						}
						if (e >= JSBI.__kMaxLengthBits) return t;
						var r = 0 | (e + 29) / 30;
						if (t.length < r) return t;
						var a = e % 30;
						if (t.length == r) {
							if (0 === a) return t;
							if (0 == t.__digit(r - 1) >>> a) return t;
						}
						return JSBI.__truncateToNBits(e, t);
					}
				},
				{
					key: "ADD",
					value: function ADD(e, t) {
						if (e = JSBI.__toPrimitive(e), t = JSBI.__toPrimitive(t), "string" == typeof e) return "string" != typeof t && (t = t.toString()), e + t;
						if ("string" == typeof t) return e.toString() + t;
						if (e = JSBI.__toNumeric(e), t = JSBI.__toNumeric(t), JSBI.__isBigInt(e) && JSBI.__isBigInt(t)) return JSBI.add(e, t);
						if ("number" == typeof e && "number" == typeof t) return e + t;
						throw new TypeError("Cannot mix BigInt and other types, use explicit conversions");
					}
				},
				{
					key: "LT",
					value: function LT(e, t) {
						return JSBI.__compare(e, t, 0);
					}
				},
				{
					key: "LE",
					value: function LE(e, t) {
						return JSBI.__compare(e, t, 1);
					}
				},
				{
					key: "GT",
					value: function GT(e, t) {
						return JSBI.__compare(e, t, 2);
					}
				},
				{
					key: "GE",
					value: function GE(e, t) {
						return JSBI.__compare(e, t, 3);
					}
				},
				{
					key: "EQ",
					value: function EQ(e, t) {
						for (;;) {
							if (JSBI.__isBigInt(e)) return JSBI.__isBigInt(t) ? JSBI.equal(e, t) : JSBI.EQ(t, e);
							if ("number" == typeof e) {
								if (JSBI.__isBigInt(t)) return JSBI.__equalToNumber(t, e);
								if ("object" != _typeof(t)) return e == t;
								t = JSBI.__toPrimitive(t);
							} else if ("string" == typeof e) {
								if (JSBI.__isBigInt(t)) return null !== (e = JSBI.__fromString(e)) && JSBI.equal(e, t);
								if ("object" != _typeof(t)) return e == t;
								t = JSBI.__toPrimitive(t);
							} else if ("boolean" == typeof e) {
								if (JSBI.__isBigInt(t)) return JSBI.__equalToNumber(t, +e);
								if ("object" != _typeof(t)) return e == t;
								t = JSBI.__toPrimitive(t);
							} else if ("symbol" == _typeof(e)) {
								if (JSBI.__isBigInt(t)) return !1;
								if ("object" != _typeof(t)) return e == t;
								t = JSBI.__toPrimitive(t);
							} else {
								if ("object" != _typeof(e)) return e == t;
								if ("object" == _typeof(t) && t.constructor !== JSBI) return e == t;
								e = JSBI.__toPrimitive(e);
							}
						}
					}
				},
				{
					key: "NE",
					value: function NE(e, t) {
						return !JSBI.EQ(e, t);
					}
				},
				{
					key: "DataViewGetBigInt64",
					value: function DataViewGetBigInt64(e, t) {
						var n = arguments.length > 2 && void 0 !== arguments[2] && arguments[2];
						return JSBI.asIntN(64, JSBI.DataViewGetBigUint64(e, t, n));
					}
				},
				{
					key: "DataViewGetBigUint64",
					value: function DataViewGetBigUint64(e, t) {
						var n = arguments.length > 2 && void 0 !== arguments[2] && arguments[2], r = _slicedToArray(n ? [4, 0] : [0, 4], 2), a = r[0], o = r[1], i = e.getUint32(t + a, n), u = e.getUint32(t + o, n), s = new JSBI(3, !1);
						return s.__setDigit(0, 0x3fffffff & u), s.__setDigit(1, (0xfffffff & i) << 2 | u >>> 30), s.__setDigit(2, i >>> 28), s.__trim();
					}
				},
				{
					key: "DataViewSetBigInt64",
					value: function DataViewSetBigInt64(e, t, n) {
						var r = arguments.length > 3 && void 0 !== arguments[3] && arguments[3];
						JSBI.DataViewSetBigUint64(e, t, n, r);
					}
				},
				{
					key: "DataViewSetBigUint64",
					value: function DataViewSetBigUint64(e, t, n) {
						var r = arguments.length > 3 && void 0 !== arguments[3] && arguments[3], a = 0, o = 0;
						if (0 < (n = JSBI.asUintN(64, n)).length && (o = n.__digit(0), 1 < n.length)) {
							var i = n.__digit(1);
							o |= i << 30, a = i >>> 2, 2 < n.length && (a |= n.__digit(2) << 28);
						}
						var u = _slicedToArray(r ? [4, 0] : [0, 4], 2), s = u[0], l = u[1];
						e.setUint32(t + s, a, r), e.setUint32(t + l, o, r);
					}
				},
				{
					key: "__zero",
					value: function __zero() {
						return new JSBI(0, !1);
					}
				},
				{
					key: "__oneDigit",
					value: function __oneDigit(e, t) {
						var n = new JSBI(1, t);
						return n.__setDigit(0, e), n;
					}
				},
				{
					key: "__decideRounding",
					value: function __decideRounding(e, t, n, r) {
						if (0 < t) return -1;
						var a;
						if (0 > t) a = -t - 1;
						else {
							if (0 === n) return -1;
							n--, r = e.__digit(n), a = 29;
						}
						var o = 1 << a;
						if (0 == (r & o)) return -1;
						if (0 != (r & (o -= 1))) return 1;
						for (; 0 < n;) if (n--, 0 !== e.__digit(n)) return 1;
						return 0;
					}
				},
				{
					key: "__fromDouble",
					value: function __fromDouble(e) {
						JSBI.__kBitConversionDouble[0] = e;
						var t, n = (2047 & JSBI.__kBitConversionInts[1] >>> 20) - 1023, r = 1 + (0 | n / 30), a = new JSBI(r, 0 > e), o = 0xfffff & JSBI.__kBitConversionInts[1] | 1048576, i = JSBI.__kBitConversionInts[0], u = n % 30, s = 0;
						if (u < 20) {
							var l = 20 - u;
							s = l + 32, t = o >>> l, o = o << 32 - l | i >>> l, i <<= 32 - l;
						} else if (20 === u) s = 32, t = o, o = i, i = 0;
						else {
							var c = u - 20;
							s = 32 - c, t = o << c | i >>> 32 - c, o = i << c, i = 0;
						}
						a.__setDigit(r - 1, t);
						for (var d = r - 2; 0 <= d; d--) 0 < s ? (s -= 30, t = o >>> 2, o = o << 30 | i >>> 2, i <<= 30) : t = 0, a.__setDigit(d, t);
						return a.__trim();
					}
				},
				{
					key: "__isWhitespace",
					value: function __isWhitespace(e) {
						return !!(13 >= e && 9 <= e) || (159 >= e ? 32 == e : 131071 >= e ? 160 == e || 5760 == e : 196607 >= e ? 10 >= (e &= 131071) || 40 == e || 41 == e || 47 == e || 95 == e || 4096 == e : 65279 == e);
					}
				},
				{
					key: "__fromString",
					value: function __fromString(e) {
						var t = arguments.length > 1 && void 0 !== arguments[1] ? arguments[1] : 0, n = 0, r = e.length, a = 0;
						if (a === r) return JSBI.__zero();
						for (var o = e.charCodeAt(a); JSBI.__isWhitespace(o);) {
							if (++a === r) return JSBI.__zero();
							o = e.charCodeAt(a);
						}
						if (43 === o) {
							if (++a === r) return null;
							o = e.charCodeAt(a), n = 1;
						} else if (45 === o) {
							if (++a === r) return null;
							o = e.charCodeAt(a), n = -1;
						}
						if (0 === t) {
							if (t = 10, 48 === o) {
								if (++a === r) return JSBI.__zero();
								if (88 === (o = e.charCodeAt(a)) || 120 === o) {
									if (t = 16, ++a === r) return null;
									o = e.charCodeAt(a);
								} else if (79 === o || 111 === o) {
									if (t = 8, ++a === r) return null;
									o = e.charCodeAt(a);
								} else if (66 === o || 98 === o) {
									if (t = 2, ++a === r) return null;
									o = e.charCodeAt(a);
								}
							}
						} else if (16 === t && 48 === o) {
							if (++a === r) return JSBI.__zero();
							if (88 === (o = e.charCodeAt(a)) || 120 === o) {
								if (++a === r) return null;
								o = e.charCodeAt(a);
							}
						}
						if (0 != n && 10 !== t) return null;
						for (; 48 === o;) {
							if (++a === r) return JSBI.__zero();
							o = e.charCodeAt(a);
						}
						var i = r - a, u = JSBI.__kMaxBitsPerChar[t], s = JSBI.__kBitsPerCharTableMultiplier - 1;
						if (i > 0x40000000 / u) return null;
						var l = new JSBI(0 | (29 + (u * i + s >>> JSBI.__kBitsPerCharTableShift)) / 30, !1), c = 10 > t ? t : 10, d = 10 < t ? t - 10 : 0;
						if (0 == (t & t - 1)) {
							u >>= JSBI.__kBitsPerCharTableShift;
							var m = [], h = [], f = !1;
							do {
								for (var p = 0, v = 0;;) {
									var D = void 0;
									if (o - 48 >>> 0 < c) D = o - 48;
									else {
										if (!((32 | o) - 97 >>> 0 < d)) {
											f = !0;
											break;
										}
										D = (32 | o) - 87;
									}
									if (v += u, p = p << u | D, ++a === r) {
										f = !0;
										break;
									}
									if (o = e.charCodeAt(a), 30 < v + u) break;
								}
								m.push(p), h.push(v);
							} while (!f);
							JSBI.__fillFromParts(l, m, h);
						} else {
							l.__initializeDigits();
							var g = !1, y = 0;
							do {
								for (var T = 0, S = 1;;) {
									var I = void 0;
									if (o - 48 >>> 0 < c) I = o - 48;
									else {
										if (!((32 | o) - 97 >>> 0 < d)) {
											g = !0;
											break;
										}
										I = (32 | o) - 87;
									}
									var C = S * t;
									if (0x3fffffff < C) break;
									if (S = C, T = T * t + I, y++, ++a === r) {
										g = !0;
										break;
									}
									o = e.charCodeAt(a);
								}
								var _ = 0 | (u * y + (s = 30 * JSBI.__kBitsPerCharTableMultiplier - 1) >>> JSBI.__kBitsPerCharTableShift) / 30;
								l.__inplaceMultiplyAdd(S, T, _);
							} while (!g);
						}
						if (a !== r) {
							if (!JSBI.__isWhitespace(o)) return null;
							for (a++; a < r; a++) if (o = e.charCodeAt(a), !JSBI.__isWhitespace(o)) return null;
						}
						return l.sign = -1 == n, l.__trim();
					}
				},
				{
					key: "__fillFromParts",
					value: function __fillFromParts(e, t, n) {
						for (var r = 0, a = 0, o = 0, i = t.length - 1; 0 <= i; i--) {
							var u = t[i], s = n[i];
							a |= u << o, 30 === (o += s) ? (e.__setDigit(r++, a), o = 0, a = 0) : 30 < o && (e.__setDigit(r++, 0x3fffffff & a), a = u >>> s - (o -= 30));
						}
						if (0 !== a) {
							if (r >= e.length) throw new Error("implementation bug");
							e.__setDigit(r++, a);
						}
						for (; r < e.length; r++) e.__setDigit(r, 0);
					}
				},
				{
					key: "__toStringBasePowerOfTwo",
					value: function __toStringBasePowerOfTwo(e, t) {
						var n = e.length, r = t - 1, a = r = (15 & (r = (51 & (r = (85 & r >>> 1) + (85 & r)) >>> 2) + (51 & r)) >>> 4) + (15 & r), o = t - 1, i = e.__digit(n - 1), u = 0 | (30 * n - JSBI.__clz30(i) + a - 1) / a;
						if (e.sign && u++, 268435456 < u) throw new Error("string too long");
						for (var s = Array(u), l = u - 1, c = 0, d = 0, m = 0; m < n - 1; m++) {
							var h = e.__digit(m), f = (c | h << d) & o;
							s[l--] = JSBI.__kConversionChars[f];
							var p = a - d;
							for (c = h >>> p, d = 30 - p; d >= a;) s[l--] = JSBI.__kConversionChars[c & o], c >>>= a, d -= a;
						}
						var v = (c | i << d) & o;
						for (s[l--] = JSBI.__kConversionChars[v], c = i >>> a - d; 0 !== c;) s[l--] = JSBI.__kConversionChars[c & o], c >>>= a;
						if (e.sign && (s[l--] = "-"), -1 != l) throw new Error("implementation bug");
						return s.join("");
					}
				},
				{
					key: "__toStringGeneric",
					value: function __toStringGeneric(e, t, n) {
						var r = e.length;
						if (0 === r) return "";
						if (1 === r) {
							var a = e.__unsignedDigit(0).toString(t);
							return !1 === n && e.sign && (a = "-" + a), a;
						}
						var o, i, u = 30 * r - JSBI.__clz30(e.__digit(r - 1)), s = JSBI.__kMaxBitsPerChar[t] - 1, l = u * JSBI.__kBitsPerCharTableMultiplier, c = 1 + (l = 0 | (l += s - 1) / s) >> 1, d = JSBI.exponentiate(JSBI.__oneDigit(t, !1), JSBI.__oneDigit(c, !1)), m = d.__unsignedDigit(0);
						if (1 === d.length && 32767 >= m) {
							(o = new JSBI(e.length, !1)).__initializeDigits();
							for (var h = 0, f = 2 * e.length - 1; 0 <= f; f--) {
								var p = h << 15 | e.__halfDigit(f);
								o.__setHalfDigit(f, 0 | p / m), h = 0 | p % m;
							}
							i = h.toString(t);
						} else {
							var v = JSBI.__absoluteDivLarge(e, d, !0, !0);
							o = v.quotient;
							var D = v.remainder.__trim();
							i = JSBI.__toStringGeneric(D, t, !0);
						}
						o.__trim();
						for (var g = JSBI.__toStringGeneric(o, t, !0); i.length < c;) i = "0" + i;
						return !1 === n && e.sign && (g = "-" + g), g + i;
					}
				},
				{
					key: "__unequalSign",
					value: function __unequalSign(e) {
						return e ? -1 : 1;
					}
				},
				{
					key: "__absoluteGreater",
					value: function __absoluteGreater(e) {
						return e ? -1 : 1;
					}
				},
				{
					key: "__absoluteLess",
					value: function __absoluteLess(e) {
						return e ? 1 : -1;
					}
				},
				{
					key: "__compareToBigInt",
					value: function __compareToBigInt(e, t) {
						var n = e.sign;
						if (n !== t.sign) return JSBI.__unequalSign(n);
						var r = JSBI.__absoluteCompare(e, t);
						return 0 < r ? JSBI.__absoluteGreater(n) : 0 > r ? JSBI.__absoluteLess(n) : 0;
					}
				},
				{
					key: "__compareToNumber",
					value: function __compareToNumber(e, t) {
						if (JSBI.__isOneDigitInt(t)) {
							var n = e.sign, r = 0 > t;
							if (n !== r) return JSBI.__unequalSign(n);
							if (0 === e.length) {
								if (r) throw new Error("implementation bug");
								return 0 === t ? 0 : -1;
							}
							if (1 < e.length) return JSBI.__absoluteGreater(n);
							var a = Math.abs(t), o = e.__unsignedDigit(0);
							return o > a ? JSBI.__absoluteGreater(n) : o < a ? JSBI.__absoluteLess(n) : 0;
						}
						return JSBI.__compareToDouble(e, t);
					}
				},
				{
					key: "__compareToDouble",
					value: function __compareToDouble(e, t) {
						if (t != t) return t;
						if (t === 1 / 0) return -1;
						if (t === -1 / 0) return 1;
						var n = e.sign;
						if (n !== 0 > t) return JSBI.__unequalSign(n);
						if (0 === t) throw new Error("implementation bug: should be handled elsewhere");
						if (0 === e.length) return -1;
						JSBI.__kBitConversionDouble[0] = t;
						var r = 2047 & JSBI.__kBitConversionInts[1] >>> 20;
						if (2047 == r) throw new Error("implementation bug: handled elsewhere");
						var a = r - 1023;
						if (0 > a) return JSBI.__absoluteGreater(n);
						var o = e.length, i = e.__digit(o - 1), u = JSBI.__clz30(i), s = 30 * o - u, l = a + 1;
						if (s < l) return JSBI.__absoluteLess(n);
						if (s > l) return JSBI.__absoluteGreater(n);
						var c = 1048576 | 0xfffff & JSBI.__kBitConversionInts[1], d = JSBI.__kBitConversionInts[0], m = 29 - u;
						if (m !== (0 | (s - 1) % 30)) throw new Error("implementation bug");
						var h, f = 0;
						if (20 > m) {
							var p = 20 - m;
							f = p + 32, h = c >>> p, c = c << 32 - p | d >>> p, d <<= 32 - p;
						} else if (20 === m) f = 32, h = c, c = d, d = 0;
						else {
							var v = m - 20;
							f = 32 - v, h = c << v | d >>> 32 - v, c = d << v, d = 0;
						}
						if ((i >>>= 0) > (h >>>= 0)) return JSBI.__absoluteGreater(n);
						if (i < h) return JSBI.__absoluteLess(n);
						for (var D = o - 2; 0 <= D; D--) {
							0 < f ? (f -= 30, h = c >>> 2, c = c << 30 | d >>> 2, d <<= 30) : h = 0;
							var g = e.__unsignedDigit(D);
							if (g > h) return JSBI.__absoluteGreater(n);
							if (g < h) return JSBI.__absoluteLess(n);
						}
						if (0 !== c || 0 !== d) {
							if (0 === f) throw new Error("implementation bug");
							return JSBI.__absoluteLess(n);
						}
						return 0;
					}
				},
				{
					key: "__equalToNumber",
					value: function __equalToNumber(e, t) {
						var n = Math.abs;
						return JSBI.__isOneDigitInt(t) ? 0 === t ? 0 === e.length : 1 === e.length && e.sign === 0 > t && e.__unsignedDigit(0) === n(t) : 0 === JSBI.__compareToDouble(e, t);
					}
				},
				{
					key: "__comparisonResultToBool",
					value: function __comparisonResultToBool(e, t) {
						return 0 === t ? 0 > e : 1 === t ? 0 >= e : 2 === t ? 0 < e : 3 === t ? 0 <= e : void 0;
					}
				},
				{
					key: "__compare",
					value: function __compare(e, t, n) {
						if (e = JSBI.__toPrimitive(e), t = JSBI.__toPrimitive(t), "string" == typeof e && "string" == typeof t) switch (n) {
							case 0: return e < t;
							case 1: return e <= t;
							case 2: return e > t;
							case 3: return e >= t;
						}
						if (JSBI.__isBigInt(e) && "string" == typeof t) return null !== (t = JSBI.__fromString(t)) && JSBI.__comparisonResultToBool(JSBI.__compareToBigInt(e, t), n);
						if ("string" == typeof e && JSBI.__isBigInt(t)) return null !== (e = JSBI.__fromString(e)) && JSBI.__comparisonResultToBool(JSBI.__compareToBigInt(e, t), n);
						if (e = JSBI.__toNumeric(e), t = JSBI.__toNumeric(t), JSBI.__isBigInt(e)) {
							if (JSBI.__isBigInt(t)) return JSBI.__comparisonResultToBool(JSBI.__compareToBigInt(e, t), n);
							if ("number" != typeof t) throw new Error("implementation bug");
							return JSBI.__comparisonResultToBool(JSBI.__compareToNumber(e, t), n);
						}
						if ("number" != typeof e) throw new Error("implementation bug");
						if (JSBI.__isBigInt(t)) return JSBI.__comparisonResultToBool(JSBI.__compareToNumber(t, e), 2 ^ n);
						if ("number" != typeof t) throw new Error("implementation bug");
						return 0 === n ? e < t : 1 === n ? e <= t : 2 === n ? e > t : 3 === n ? e >= t : void 0;
					}
				},
				{
					key: "__absoluteAdd",
					value: function __absoluteAdd(e, t, n) {
						if (e.length < t.length) return JSBI.__absoluteAdd(t, e, n);
						if (0 === e.length) return e;
						if (0 === t.length) return e.sign === n ? e : JSBI.unaryMinus(e);
						var r = e.length;
						(0 === e.__clzmsd() || t.length === e.length && 0 === t.__clzmsd()) && r++;
						for (var a = new JSBI(r, n), o = 0, i = 0; i < t.length; i++) {
							var u = e.__digit(i) + t.__digit(i) + o;
							o = u >>> 30, a.__setDigit(i, 0x3fffffff & u);
						}
						for (; i < e.length; i++) {
							var s = e.__digit(i) + o;
							o = s >>> 30, a.__setDigit(i, 0x3fffffff & s);
						}
						return i < a.length && a.__setDigit(i, o), a.__trim();
					}
				},
				{
					key: "__absoluteSub",
					value: function __absoluteSub(e, t, n) {
						if (0 === e.length) return e;
						if (0 === t.length) return e.sign === n ? e : JSBI.unaryMinus(e);
						for (var r = new JSBI(e.length, n), a = 0, o = 0; o < t.length; o++) {
							var i = e.__digit(o) - t.__digit(o) - a;
							a = 1 & i >>> 30, r.__setDigit(o, 0x3fffffff & i);
						}
						for (; o < e.length; o++) {
							var u = e.__digit(o) - a;
							a = 1 & u >>> 30, r.__setDigit(o, 0x3fffffff & u);
						}
						return r.__trim();
					}
				},
				{
					key: "__absoluteAddOne",
					value: function __absoluteAddOne(e, t) {
						var n = arguments.length > 2 && void 0 !== arguments[2] ? arguments[2] : null, r = e.length;
						null === n ? n = new JSBI(r, t) : n.sign = t;
						for (var a = 1, o = 0; o < r; o++) {
							var i = e.__digit(o) + a;
							a = i >>> 30, n.__setDigit(o, 0x3fffffff & i);
						}
						return 0 != a && n.__setDigitGrow(r, 1), n;
					}
				},
				{
					key: "__absoluteSubOne",
					value: function __absoluteSubOne(e, t) {
						for (var n = e.length, r = new JSBI(t = t || n, !1), a = 1, o = 0; o < n; o++) {
							var i = e.__digit(o) - a;
							a = 1 & i >>> 30, r.__setDigit(o, 0x3fffffff & i);
						}
						if (0 != a) throw new Error("implementation bug");
						for (var u = n; u < t; u++) r.__setDigit(u, 0);
						return r;
					}
				},
				{
					key: "__absoluteAnd",
					value: function __absoluteAnd(e, t) {
						var n = arguments.length > 2 && void 0 !== arguments[2] ? arguments[2] : null, r = e.length, a = t.length, o = a;
						if (r < a) {
							o = r;
							var i = e, u = r;
							e = t, r = a, t = i, a = u;
						}
						var s = o;
						null === n ? n = new JSBI(s, !1) : s = n.length;
						for (var l = 0; l < o; l++) n.__setDigit(l, e.__digit(l) & t.__digit(l));
						for (; l < s; l++) n.__setDigit(l, 0);
						return n;
					}
				},
				{
					key: "__absoluteAndNot",
					value: function __absoluteAndNot(e, t) {
						var n = arguments.length > 2 && void 0 !== arguments[2] ? arguments[2] : null, r = e.length, a = t.length, o = a;
						r < a && (o = r);
						var i = r;
						null === n ? n = new JSBI(i, !1) : i = n.length;
						for (var u = 0; u < o; u++) n.__setDigit(u, e.__digit(u) & ~t.__digit(u));
						for (; u < r; u++) n.__setDigit(u, e.__digit(u));
						for (; u < i; u++) n.__setDigit(u, 0);
						return n;
					}
				},
				{
					key: "__absoluteOr",
					value: function __absoluteOr(e, t) {
						var n = arguments.length > 2 && void 0 !== arguments[2] ? arguments[2] : null, r = e.length, a = t.length, o = a;
						if (r < a) {
							o = r;
							var i = e, u = r;
							e = t, r = a, t = i, a = u;
						}
						var s = r;
						null === n ? n = new JSBI(s, !1) : s = n.length;
						for (var l = 0; l < o; l++) n.__setDigit(l, e.__digit(l) | t.__digit(l));
						for (; l < r; l++) n.__setDigit(l, e.__digit(l));
						for (; l < s; l++) n.__setDigit(l, 0);
						return n;
					}
				},
				{
					key: "__absoluteXor",
					value: function __absoluteXor(e, t) {
						var n = arguments.length > 2 && void 0 !== arguments[2] ? arguments[2] : null, r = e.length, a = t.length, o = a;
						if (r < a) {
							o = r;
							var i = e, u = r;
							e = t, r = a, t = i, a = u;
						}
						var s = r;
						null === n ? n = new JSBI(s, !1) : s = n.length;
						for (var l = 0; l < o; l++) n.__setDigit(l, e.__digit(l) ^ t.__digit(l));
						for (; l < r; l++) n.__setDigit(l, e.__digit(l));
						for (; l < s; l++) n.__setDigit(l, 0);
						return n;
					}
				},
				{
					key: "__absoluteCompare",
					value: function __absoluteCompare(e, t) {
						var n = e.length - t.length;
						if (0 != n) return n;
						for (var r = e.length - 1; 0 <= r && e.__digit(r) === t.__digit(r);) r--;
						return 0 > r ? 0 : e.__unsignedDigit(r) > t.__unsignedDigit(r) ? 1 : -1;
					}
				},
				{
					key: "__multiplyAccumulate",
					value: function __multiplyAccumulate(e, t, n, r) {
						if (0 !== t) {
							for (var a, o = 32767 & t, i = t >>> 15, u = 0, s = 0, l = 0; l < e.length; l++, r++) {
								a = n.__digit(r);
								var c = e.__digit(l), d = 32767 & c, m = c >>> 15, h = JSBI.__imul(d, o), f = JSBI.__imul(d, i), p = JSBI.__imul(m, o);
								u = (a += s + h + u) >>> 30, a &= 0x3fffffff, u += (a += ((32767 & f) << 15) + ((32767 & p) << 15)) >>> 30, s = JSBI.__imul(m, i) + (f >>> 15) + (p >>> 15), n.__setDigit(r, 0x3fffffff & a);
							}
							for (; 0 != u || 0 !== s; r++) {
								var v = n.__digit(r);
								v += u + s, s = 0, u = v >>> 30, n.__setDigit(r, 0x3fffffff & v);
							}
						}
					}
				},
				{
					key: "__internalMultiplyAdd",
					value: function __internalMultiplyAdd(e, t, n, r, a) {
						for (var o = n, i = 0, u = 0; u < r; u++) {
							var s = e.__digit(u), l = JSBI.__imul(32767 & s, t), c = JSBI.__imul(s >>> 15, t), d = l + ((32767 & c) << 15) + i + o;
							o = d >>> 30, i = c >>> 15, a.__setDigit(u, 0x3fffffff & d);
						}
						if (a.length > r) for (a.__setDigit(r++, o + i); r < a.length;) a.__setDigit(r++, 0);
						else if (0 !== o + i) throw new Error("implementation bug");
					}
				},
				{
					key: "__absoluteDivSmall",
					value: function __absoluteDivSmall(e, t) {
						var n = arguments.length > 2 && void 0 !== arguments[2] ? arguments[2] : null;
						null === n && (n = new JSBI(e.length, !1));
						for (var r, a = 0, o = 2 * e.length - 1; 0 <= o; o -= 2) {
							var i = 0 | (r = (a << 15 | e.__halfDigit(o)) >>> 0) / t, u = 0 | (r = ((a = 0 | r % t) << 15 | e.__halfDigit(o - 1)) >>> 0) / t;
							a = 0 | r % t, n.__setDigit(o >>> 1, i << 15 | u);
						}
						return n;
					}
				},
				{
					key: "__absoluteModSmall",
					value: function __absoluteModSmall(e, t) {
						for (var n = 0, r = 2 * e.length - 1; 0 <= r; r--) n = 0 | ((n << 15 | e.__halfDigit(r)) >>> 0) % t;
						return n;
					}
				},
				{
					key: "__absoluteDivLarge",
					value: function __absoluteDivLarge(e, t, n, r) {
						var a = t.__halfDigitLength(), o = t.length, i = e.__halfDigitLength() - a, u = null;
						n && (u = new JSBI(i + 2 >>> 1, !1)).__initializeDigits();
						var s = new JSBI(a + 2 >>> 1, !1);
						s.__initializeDigits();
						var l = JSBI.__clz15(t.__halfDigit(a - 1));
						0 < l && (t = JSBI.__specialLeftShift(t, l, 0));
						for (var c, d = JSBI.__specialLeftShift(e, l, 1), m = t.__halfDigit(a - 1), h = 0, f = i; 0 <= f; f--) {
							c = 32767;
							var p = d.__halfDigit(f + a);
							if (p !== m) {
								var v = (p << 15 | d.__halfDigit(f + a - 1)) >>> 0;
								c = 0 | v / m;
								for (var D = 0 | v % m, g = t.__halfDigit(a - 2), y = d.__halfDigit(f + a - 2); JSBI.__imul(c, g) >>> 0 > (D << 16 | y) >>> 0 && (c--, !(32767 < (D += m))););
							}
							JSBI.__internalMultiplyAdd(t, c, 0, o, s);
							var T = d.__inplaceSub(s, f, a + 1);
							0 !== T && (T = d.__inplaceAdd(t, f, a), d.__setHalfDigit(f + a, 32767 & d.__halfDigit(f + a) + T), c--), n && (1 & f ? h = c << 15 : u.__setDigit(f >>> 1, h | c));
						}
						if (r) return d.__inplaceRightShift(l), n ? {
							quotient: u,
							remainder: d
						} : d;
						if (n) return u;
						throw new Error("unreachable");
					}
				},
				{
					key: "__clz15",
					value: function __clz15(e) {
						return JSBI.__clz30(e) - 15;
					}
				},
				{
					key: "__specialLeftShift",
					value: function __specialLeftShift(e, t, n) {
						var r = e.length, a = new JSBI(r + n, !1);
						if (0 === t) {
							for (var o = 0; o < r; o++) a.__setDigit(o, e.__digit(o));
							return 0 < n && a.__setDigit(r, 0), a;
						}
						for (var i = 0, u = 0; u < r; u++) {
							var s = e.__digit(u);
							a.__setDigit(u, 0x3fffffff & s << t | i), i = s >>> 30 - t;
						}
						return 0 < n && a.__setDigit(r, i), a;
					}
				},
				{
					key: "__leftShiftByAbsolute",
					value: function __leftShiftByAbsolute(e, t) {
						var n = JSBI.__toShiftAmount(t);
						if (0 > n) throw new RangeError("BigInt too big");
						var r = 0 | n / 30, a = n % 30, o = e.length, i = 0 !== a && 0 != e.__digit(o - 1) >>> 30 - a, u = o + r + (i ? 1 : 0), s = new JSBI(u, e.sign);
						if (0 === a) {
							for (var l = 0; l < r; l++) s.__setDigit(l, 0);
							for (; l < u; l++) s.__setDigit(l, e.__digit(l - r));
						} else {
							for (var c = 0, d = 0; d < r; d++) s.__setDigit(d, 0);
							for (var m = 0; m < o; m++) {
								var h = e.__digit(m);
								s.__setDigit(m + r, 0x3fffffff & h << a | c), c = h >>> 30 - a;
							}
							if (i) s.__setDigit(o + r, c);
							else if (0 !== c) throw new Error("implementation bug");
						}
						return s.__trim();
					}
				},
				{
					key: "__rightShiftByAbsolute",
					value: function __rightShiftByAbsolute(e, t) {
						var n = e.length, r = e.sign, a = JSBI.__toShiftAmount(t);
						if (0 > a) return JSBI.__rightShiftByMaximum(r);
						var o = 0 | a / 30, i = a % 30, u = n - o;
						if (0 >= u) return JSBI.__rightShiftByMaximum(r);
						var s = !1;
						if (r) {
							if (0 != (e.__digit(o) & (1 << i) - 1)) s = !0;
							else for (var l = 0; l < o; l++) if (0 !== e.__digit(l)) {
								s = !0;
								break;
							}
						}
						s && 0 === i && 0 == ~e.__digit(n - 1) && u++;
						var c = new JSBI(u, r);
						if (0 === i) {
							c.__setDigit(u - 1, 0);
							for (var d = o; d < n; d++) c.__setDigit(d - o, e.__digit(d));
						} else {
							for (var m = e.__digit(o) >>> i, h = n - o - 1, f = 0; f < h; f++) {
								var p = e.__digit(f + o + 1);
								c.__setDigit(f, 0x3fffffff & p << 30 - i | m), m = p >>> i;
							}
							c.__setDigit(h, m);
						}
						return s && (c = JSBI.__absoluteAddOne(c, !0, c)), c.__trim();
					}
				},
				{
					key: "__rightShiftByMaximum",
					value: function __rightShiftByMaximum(e) {
						return e ? JSBI.__oneDigit(1, !0) : JSBI.__zero();
					}
				},
				{
					key: "__toShiftAmount",
					value: function __toShiftAmount(e) {
						if (1 < e.length) return -1;
						var t = e.__unsignedDigit(0);
						return t > JSBI.__kMaxLengthBits ? -1 : t;
					}
				},
				{
					key: "__toPrimitive",
					value: function __toPrimitive(e) {
						var t = arguments.length > 1 && void 0 !== arguments[1] ? arguments[1] : "default";
						if ("object" != _typeof(e)) return e;
						if (e.constructor === JSBI) return e;
						if ("undefined" != typeof Symbol && "symbol" == _typeof(Symbol.toPrimitive)) {
							var n = e[Symbol.toPrimitive];
							if (n) {
								var r = n(t);
								if ("object" != _typeof(r)) return r;
								throw new TypeError("Cannot convert object to primitive value");
							}
						}
						var a = e.valueOf;
						if (a) {
							var o = a.call(e);
							if ("object" != _typeof(o)) return o;
						}
						var i = e.toString;
						if (i) {
							var u = i.call(e);
							if ("object" != _typeof(u)) return u;
						}
						throw new TypeError("Cannot convert object to primitive value");
					}
				},
				{
					key: "__toNumeric",
					value: function __toNumeric(e) {
						return JSBI.__isBigInt(e) ? e : +e;
					}
				},
				{
					key: "__isBigInt",
					value: function __isBigInt(e) {
						return "object" == _typeof(e) && null !== e && e.constructor === JSBI;
					}
				},
				{
					key: "__truncateToNBits",
					value: function __truncateToNBits(e, t) {
						for (var n = 0 | (e + 29) / 30, r = new JSBI(n, t.sign), a = n - 1, o = 0; o < a; o++) r.__setDigit(o, t.__digit(o));
						var i = t.__digit(a);
						if (0 != e % 30) {
							var u = 32 - e % 30;
							i = i << u >>> u;
						}
						return r.__setDigit(a, i), r.__trim();
					}
				},
				{
					key: "__truncateAndSubFromPowerOfTwo",
					value: function __truncateAndSubFromPowerOfTwo(e, t, n) {
						for (var r = Math.min, a = 0 | (e + 29) / 30, o = new JSBI(a, n), i = 0, u = a - 1, s = 0, l = r(u, t.length); i < l; i++) {
							var c = 0 - t.__digit(i) - s;
							s = 1 & c >>> 30, o.__setDigit(i, 0x3fffffff & c);
						}
						for (; i < u; i++) o.__setDigit(i, 0 | 0x3fffffff & -s);
						var d, m = u < t.length ? t.__digit(u) : 0, h = e % 30;
						if (0 == h) d = 0 - m - s, d &= 0x3fffffff;
						else {
							var f = 32 - h, p = 1 << 32 - f;
							d = p - (m = m << f >>> f) - s, d &= p - 1;
						}
						return o.__setDigit(u, d), o.__trim();
					}
				},
				{
					key: "__digitPow",
					value: function __digitPow(e, t) {
						for (var n = 1; 0 < t;) 1 & t && (n *= e), t >>>= 1, e *= e;
						return n;
					}
				},
				{
					key: "__isOneDigitInt",
					value: function __isOneDigitInt(e) {
						return (0x3fffffff & e) === e;
					}
				}
			]), JSBI;
		}(_wrapNativeSuper(Array));
		t.__kMaxLength = 33554432, t.__kMaxLengthBits = t.__kMaxLength << 5, t.__kMaxBitsPerChar = [
			0,
			0,
			32,
			51,
			64,
			75,
			83,
			90,
			96,
			102,
			107,
			111,
			115,
			119,
			122,
			126,
			128,
			131,
			134,
			136,
			139,
			141,
			143,
			145,
			147,
			149,
			151,
			153,
			154,
			156,
			158,
			159,
			160,
			162,
			163,
			165,
			166
		], t.__kBitsPerCharTableShift = 5, t.__kBitsPerCharTableMultiplier = 1 << t.__kBitsPerCharTableShift, t.__kConversionChars = [
			"0",
			"1",
			"2",
			"3",
			"4",
			"5",
			"6",
			"7",
			"8",
			"9",
			"a",
			"b",
			"c",
			"d",
			"e",
			"f",
			"g",
			"h",
			"i",
			"j",
			"k",
			"l",
			"m",
			"n",
			"o",
			"p",
			"q",
			"r",
			"s",
			"t",
			"u",
			"v",
			"w",
			"x",
			"y",
			"z"
		], t.__kBitConversionBuffer = /* @__PURE__ */ new ArrayBuffer(8), t.__kBitConversionDouble = new Float64Array(t.__kBitConversionBuffer), t.__kBitConversionInts = new Int32Array(t.__kBitConversionBuffer), t.__clz30 = Math.clz32 ? function(e) {
			return Math.clz32(e) - 2;
		} : function(e) {
			return 0 === e ? 30 : 0 | 29 - (0 | Math.log(e >>> 0) / Math.LN2);
		}, t.__imul = Math.imul || function(e, t) {
			return 0 | e * t;
		};
		var n, r, a = t.BigInt(0), o = t.BigInt(1), i = t.BigInt(2), u = t.BigInt(10), s = t.BigInt(24), l = t.BigInt(60), c = t.BigInt(1e3), d = t.BigInt(1e6), m = t.BigInt(1e9), h = t.multiply(t.BigInt(3600), m), f = t.multiply(l, m), p = t.multiply(h, s);
		function ensureJSBI(e) {
			return "bigint" == typeof e ? t.BigInt(e.toString(10)) : e;
		}
		function isEven(e) {
			return t.equal(t.remainder(e, i), a);
		}
		function abs(e) {
			return t.lessThan(e, a) ? t.unaryMinus(e) : e;
		}
		function compare(e, n) {
			return t.lessThan(e, n) ? -1 : t.greaterThan(e, n) ? 1 : 0;
		}
		function divmod(e, n) {
			return {
				quotient: t.divide(e, n),
				remainder: t.remainder(e, n)
			};
		}
		var v = "slot-epochNanoSeconds", D = "slot-iso-date", g = "slot-iso-date-time", y = "slot-time", T = "slot-calendar", S = "slot-date-brand", I = "slot-year-month-brand", C = "slot-month-day-brand", _ = "slot-time-zone", O = "slot-years", b = "slot-months", w = "slot-weeks", k = "slot-days", E = "slot-hours", B = "slot-minutes", R = "slot-seconds", G = "slot-milliseconds", M = "slot-microseconds", A = "slot-nanoseconds", P = "date", j = "ym", N = "md", Y = "time", J = "datetime", L = "instant", Z = "original", U = "timezone-canonical", x = "timezone-original", H = "calendar-id", W = "locale", z = "options", q = /* @__PURE__ */ new WeakMap(), $ = Symbol.for("@@Temporal__GetSlots");
		(n = globalThis)[$] || (n[$] = function _GetSlots(e) {
			return q.get(e);
		});
		var V = globalThis[$], K = Symbol.for("@@Temporal__CreateSlots");
		(r = globalThis)[K] || (r[K] = function _CreateSlots(e) {
			q.set(e, Object.create(null));
		});
		var X, Q = globalThis[K];
		function HasSlot(e) {
			if (!e || "object" !== _typeof(e)) return !1;
			for (var t = V(e), n = arguments.length, r = new Array(n > 1 ? n - 1 : 0), a = 1; a < n; a++) r[a - 1] = arguments[a];
			return !!t && r.every((function(e) {
				return e in t;
			}));
		}
		function GetSlot(e, t) {
			var n, r = null === (n = V(e)) || void 0 === n ? void 0 : n[t];
			if (void 0 === r) throw new TypeError("Missing internal slot ".concat(t));
			return r;
		}
		function SetSlot(e, t, n) {
			var r = V(e);
			if (void 0 === r) throw new TypeError("Missing slots for the given container");
			if (r[t]) throw new TypeError("".concat(t, " already has set"));
			r[t] = n;
		}
		var ee = {};
		function MakeIntrinsicClass(e, t) {
			Object.defineProperty(e.prototype, Symbol.toStringTag, {
				value: t,
				writable: !1,
				enumerable: !1,
				configurable: !0
			});
			for (var n = Object.getOwnPropertyNames(e), r = 0; r < n.length; r++) {
				var a = n[r], o = Object.getOwnPropertyDescriptor(e, a);
				o.configurable && o.enumerable && (o.enumerable = !1, Object.defineProperty(e, a, o));
			}
			for (var i = Object.getOwnPropertyNames(e.prototype), u = 0; u < i.length; u++) {
				var s = i[u], l = Object.getOwnPropertyDescriptor(e.prototype, s);
				l.configurable && l.enumerable && (l.enumerable = !1, Object.defineProperty(e.prototype, s, l));
			}
			DefineIntrinsic(t, e), DefineIntrinsic("".concat(t, ".prototype"), e.prototype);
		}
		function DefineIntrinsic(e, t) {
			var n = "%".concat(e, "%");
			if (void 0 !== ee[n]) throw new Error("intrinsic ".concat(e, " already exists"));
			ee[n] = t;
		}
		function GetIntrinsic(e) {
			return ee[e];
		}
		function TruncatingDivModByPowerOf10(e, t) {
			var n = e;
			if (0 === n) return {
				div: n,
				mod: n
			};
			var r = Math.sign(n);
			n = Math.abs(n);
			var a = Math.trunc(1 + Math.log10(n));
			if (t >= a) return {
				div: 0 * r,
				mod: r * n
			};
			if (0 === t) return {
				div: r * n,
				mod: 0 * r
			};
			var o = n.toPrecision(a);
			return {
				div: r * Number.parseInt(o.slice(0, a - t), 10),
				mod: r * Number.parseInt(o.slice(a - t), 10)
			};
		}
		function FMAPowerOf10(e, t, n) {
			var r = e, a = n;
			if (0 === r) return a;
			var o = Math.sign(r) || Math.sign(a);
			r = Math.abs(r), a = Math.abs(a);
			var i = r.toPrecision(Math.trunc(1 + Math.log10(r)));
			if (0 === a) return o * Number.parseInt(i + "0".repeat(t), 10);
			var u = i + a.toPrecision(Math.trunc(1 + Math.log10(a))).padStart(t, "0");
			return o * Number.parseInt(u, 10);
		}
		function GetUnsignedRoundingMode(e, t) {
			var n = "negative" === t;
			switch (e) {
				case "ceil": return n ? "zero" : "infinity";
				case "floor": return n ? "infinity" : "zero";
				case "expand": return "infinity";
				case "trunc": return "zero";
				case "halfCeil": return n ? "half-zero" : "half-infinity";
				case "halfFloor": return n ? "half-infinity" : "half-zero";
				case "halfExpand": return "half-infinity";
				case "halfTrunc": return "half-zero";
				case "halfEven": return "half-even";
			}
		}
		function ApplyUnsignedRoundingMode(e, t, n, r, a) {
			return "zero" === a ? e : "infinity" === a ? t : n < 0 ? e : n > 0 ? t : "half-zero" === a ? e : "half-infinity" === a ? t : r ? e : t;
		}
		_defineProperty(X = {}, "Intl.DateTimeFormat", (function IntlDateTimeFormat(e, t, n) {
			return n(GetSlot(this, Z), _objectSpread2({ depth: e }, t));
		})), _defineProperty(X, "Temporal.Duration", (function TemporalDuration(e, t) {
			var n = t.stylize(this._repr_, "special");
			if (e < 1) return n;
			for (var r = [], a = [
				"years",
				"months",
				"weeks",
				"days",
				"hours",
				"minutes",
				"seconds",
				"milliseconds",
				"microseconds",
				"nanoseconds"
			], o = 0; o < a.length; o++) {
				var i = a[o];
				0 !== this[i] && r.push("  ".concat(i, ": ").concat(t.stylize(this[i], "number")));
			}
			return n + " {\n" + r.join(",\n") + "\n}";
		}));
		var te = function() {
			function TimeDuration(e) {
				_classCallCheck(this, TimeDuration), this.totalNs = ensureJSBI(e), this.sec = t.toNumber(t.divide(this.totalNs, m)), this.subsec = t.toNumber(t.remainder(this.totalNs, m));
			}
			return _createClass(TimeDuration, [
				{
					key: "abs",
					value: function abs$1() {
						return new TimeDuration(abs(this.totalNs));
					}
				},
				{
					key: "add",
					value: function add(e) {
						return TimeDuration.validateNew(t.add(this.totalNs, e.totalNs), "sum");
					}
				},
				{
					key: "add24HourDays",
					value: function add24HourDays(e) {
						return TimeDuration.validateNew(t.add(this.totalNs, t.multiply(t.BigInt(e), p)), "sum");
					}
				},
				{
					key: "addToEpochNs",
					value: function addToEpochNs(e) {
						return t.add(ensureJSBI(e), this.totalNs);
					}
				},
				{
					key: "cmp",
					value: function cmp(e) {
						return compare(this.totalNs, e.totalNs);
					}
				},
				{
					key: "divmod",
					value: function divmod$1(e) {
						var n = divmod(this.totalNs, t.BigInt(e)), r = n.quotient, a = n.remainder;
						return {
							quotient: t.toNumber(r),
							remainder: new TimeDuration(a)
						};
					}
				},
				{
					key: "fdiv",
					value: function fdiv(e) {
						for (var n, r = ensureJSBI(e), o = t.BigInt(r), i = divmod(this.totalNs, o), s = i.quotient, l = i.remainder, c = [], d = (t.lessThan(this.totalNs, a) ? -1 : 1) * Math.sign(t.toNumber(r)); !t.equal(l, a) && c.length < 50;) {
							var m = divmod(l = t.multiply(l, u), o);
							n = m.quotient, l = m.remainder, c.push(Math.abs(t.toNumber(n)));
						}
						return d * Number(abs(s).toString() + "." + c.join(""));
					}
				},
				{
					key: "isZero",
					value: function isZero() {
						return t.equal(this.totalNs, a);
					}
				},
				{
					key: "round",
					value: function round(e, n) {
						var r = ensureJSBI(e);
						if (t.equal(r, o)) return this;
						var u = divmod(this.totalNs, r), s = u.quotient, l = u.remainder, c = t.lessThan(this.totalNs, a) ? "negative" : "positive", d = t.multiply(abs(s), r), m = t.add(d, r), h = compare(abs(t.multiply(l, i)), r), f = GetUnsignedRoundingMode(n, c), p = t.equal(abs(this.totalNs), d) ? d : ApplyUnsignedRoundingMode(d, m, h, isEven(s), f), v = "positive" === c ? p : t.unaryMinus(p);
						return TimeDuration.validateNew(v, "rounding");
					}
				},
				{
					key: "sign",
					value: function sign() {
						return this.cmp(new TimeDuration(a));
					}
				},
				{
					key: "subtract",
					value: function subtract(e) {
						return TimeDuration.validateNew(t.subtract(this.totalNs, e.totalNs), "difference");
					}
				}
			], [
				{
					key: "validateNew",
					value: function validateNew(e, n) {
						if (t.greaterThan(abs(e), TimeDuration.MAX)) throw new RangeError("".concat(n, " of duration time units cannot exceed ").concat(TimeDuration.MAX, " s"));
						return new TimeDuration(e);
					}
				},
				{
					key: "fromEpochNsDiff",
					value: function fromEpochNsDiff(e, n) {
						return new TimeDuration(t.subtract(ensureJSBI(e), ensureJSBI(n)));
					}
				},
				{
					key: "fromComponents",
					value: function fromComponents(e, n, r, a, o, i) {
						var u = t.add(t.add(t.add(t.add(t.add(t.BigInt(i), t.multiply(t.BigInt(o), c)), t.multiply(t.BigInt(a), d)), t.multiply(t.BigInt(r), m)), t.multiply(t.BigInt(n), f)), t.multiply(t.BigInt(e), h));
						return TimeDuration.validateNew(u, "total");
					}
				}
			]), TimeDuration;
		}();
		te.MAX = t.BigInt("9007199254740991999999999"), te.ZERO = new te(a);
		var ne = /[A-Za-z._][A-Za-z._0-9+-]*/, re = new RegExp("(?:".concat(/(?:[+-](?:[01][0-9]|2[0-3])(?::?[0-5][0-9])?)/.source, "|(?:").concat(ne.source, ")(?:\\/(?:").concat(ne.source, "))*)")), ae = /(?:[+-]\d{6}|\d{4})/, oe = /(?:0[1-9]|1[0-2])/, ie = /(?:0[1-9]|[12]\d|3[01])/, ue = new RegExp("(".concat(ae.source, ")(?:-(").concat(oe.source, ")-(").concat(ie.source, ")|(").concat(oe.source, ")(").concat(ie.source, "))")), se = /(\d{2})(?::(\d{2})(?::(\d{2})(?:[.,](\d{1,9}))?)?|(\d{2})(?:(\d{2})(?:[.,](\d{1,9}))?)?)?/, le = /((?:[+-])(?:[01][0-9]|2[0-3])(?::?(?:[0-5][0-9])(?::?(?:[0-5][0-9])(?:[.,](?:\d{1,9}))?)?)?)/, ce = new RegExp("([zZ])|".concat(le.source, "?")), de = /\[(!)?([a-z_][a-z0-9_-]*)=([A-Za-z0-9]+(?:-[A-Za-z0-9]+)*)\]/g, me = new RegExp([
			"^".concat(ue.source),
			"(?:(?:[tT]|\\s+)".concat(se.source, "(?:").concat(ce.source, ")?)?"),
			"(?:\\[!?(".concat(re.source, ")\\])?"),
			"((?:".concat(de.source, ")*)$")
		].join("")), he = new RegExp([
			"^[tT]?".concat(se.source),
			"(?:".concat(ce.source, ")?"),
			"(?:\\[!?".concat(re.source, "\\])?"),
			"((?:".concat(de.source, ")*)$")
		].join("")), fe = new RegExp("^(".concat(ae.source, ")-?(").concat(oe.source, ")(?:\\[!?").concat(re.source, "\\])?((?:").concat(de.source, ")*)$")), pe = new RegExp("^(?:--)?(".concat(oe.source, ")-?(").concat(ie.source, ")(?:\\[!?").concat(re.source, "\\])?((?:").concat(de.source, ")*)$")), ve = /(\d+)(?:[.,](\d{1,9}))?/, De = new RegExp("(?:".concat(ve.source, "H)?(?:").concat(ve.source, "M)?(?:").concat(ve.source, "S)?")), ge = new RegExp("^([+-])?P".concat(/(?:(\d+)Y)?(?:(\d+)M)?(?:(\d+)W)?(?:(\d+)D)?/.source, "(?:T(?!$)").concat(De.source, ")?$"), "i"), ye = 864e5, Te = 1e6 * ye, Se = 6e10, Ie = 1e8 * ye, Ce = epochMsToNs(Ie), _e = t.unaryMinus(Ce), Oe = t.add(t.subtract(_e, p), o), be = t.subtract(t.add(Ce, p), o), we = 146097 * ye, Fe = -271821, ke = 275760, Ee = Date.UTC(1847, 0, 1), Be = [
			"iso8601",
			"hebrew",
			"islamic",
			"islamic-umalqura",
			"islamic-tbla",
			"islamic-civil",
			"islamic-rgsa",
			"islamicc",
			"persian",
			"ethiopic",
			"ethioaa",
			"ethiopic-amete-alem",
			"coptic",
			"chinese",
			"dangi",
			"roc",
			"indian",
			"buddhist",
			"japanese",
			"gregory"
		], Re = /* @__PURE__ */ new Set([
			"ACT",
			"AET",
			"AGT",
			"ART",
			"AST",
			"BET",
			"BST",
			"CAT",
			"CNT",
			"CST",
			"CTT",
			"EAT",
			"ECT",
			"IET",
			"IST",
			"JST",
			"MIT",
			"NET",
			"NST",
			"PLT",
			"PNT",
			"PRT",
			"PST",
			"SST",
			"VST"
		]);
		function IsObject(e) {
			return "object" === _typeof(e) && null !== e || "function" == typeof e;
		}
		function ToNumber(e) {
			if ("bigint" == typeof e) throw new TypeError("Cannot convert BigInt to number");
			return Number(e);
		}
		function ToString(e) {
			if ("symbol" === _typeof(e)) throw new TypeError("Cannot convert a Symbol value to a String");
			return String(e);
		}
		function ToIntegerWithTruncation(e) {
			var t = ToNumber(e);
			if (0 === t) return 0;
			if (Number.isNaN(t) || t === 1 / 0 || t === -1 / 0) throw new RangeError("invalid number value");
			var n = Math.trunc(t);
			return 0 === n ? 0 : n;
		}
		function ToPositiveIntegerWithTruncation(e, t) {
			var n = ToIntegerWithTruncation(e);
			if (n <= 0) {
				if (void 0 !== t) throw new RangeError("property '".concat(t, "' cannot be a a number less than one"));
				throw new RangeError("Cannot convert a number less than one to a positive integer");
			}
			return n;
		}
		function ToIntegerIfIntegral(e) {
			var t = ToNumber(e);
			if (Number.isNaN(t)) throw new RangeError("not a number");
			if (t === 1 / 0 || t === -1 / 0) throw new RangeError("infinity is out of range");
			if (!function IsIntegralNumber(e) {
				if ("number" != typeof e || Number.isNaN(e) || e === 1 / 0 || e === -1 / 0) return !1;
				var t = Math.abs(e);
				return Math.floor(t) === t;
			}(t)) throw new RangeError("unsupported fractional value ".concat(e));
			return 0 === t ? 0 : t;
		}
		function ToZeroPaddedDecimalString(e, t) {
			return String(e).padStart(t, "0");
		}
		function RequireString(e) {
			if ("string" != typeof e) throw new TypeError("expected a string, not ".concat(String(e)));
			return e;
		}
		function ToPrimitive(e, t) {
			if (IsObject(e)) {
				var n = null == e ? void 0 : e.toString();
				if ("string" == typeof n || "number" == typeof n) return n;
				throw new TypeError("Cannot convert object to primitive value");
			}
			return e;
		}
		var Ge = [
			"era",
			"eraYear",
			"year",
			"month",
			"monthCode",
			"day",
			"hour",
			"minute",
			"second",
			"millisecond",
			"microsecond",
			"nanosecond",
			"offset",
			"timeZone"
		], Me = {
			era: ToString,
			eraYear: ToIntegerWithTruncation,
			year: ToIntegerWithTruncation,
			month: ToPositiveIntegerWithTruncation,
			monthCode: function ToSyntacticallyValidMonthCode(e) {
				var t = RequireString(ToPrimitive(e));
				if (t.length < 3 || t.length > 4 || "M" !== t[0] || -1 === "0123456789".indexOf(t[1]) || -1 === "0123456789".indexOf(t[2]) || t[1] + t[2] === "00" && "L" !== t[3] || "L" !== t[3] && void 0 !== t[3]) throw new RangeError("bad month code ".concat(t, "; must match M01-M99 or M00L-M99L"));
				return t;
			},
			day: ToPositiveIntegerWithTruncation,
			hour: ToIntegerWithTruncation,
			minute: ToIntegerWithTruncation,
			second: ToIntegerWithTruncation,
			millisecond: ToIntegerWithTruncation,
			microsecond: ToIntegerWithTruncation,
			nanosecond: ToIntegerWithTruncation,
			offset: function ToOffsetString(e) {
				var t = RequireString(ToPrimitive(e));
				return ParseDateTimeUTCOffset(t), t;
			},
			timeZone: ToTemporalTimeZoneIdentifier
		}, Ae = {
			hour: 0,
			minute: 0,
			second: 0,
			millisecond: 0,
			microsecond: 0,
			nanosecond: 0
		}, Pe = [
			[
				"years",
				"year",
				"date"
			],
			[
				"months",
				"month",
				"date"
			],
			[
				"weeks",
				"week",
				"date"
			],
			[
				"days",
				"day",
				"date"
			],
			[
				"hours",
				"hour",
				"time"
			],
			[
				"minutes",
				"minute",
				"time"
			],
			[
				"seconds",
				"second",
				"time"
			],
			[
				"milliseconds",
				"millisecond",
				"time"
			],
			[
				"microseconds",
				"microsecond",
				"time"
			],
			[
				"nanoseconds",
				"nanosecond",
				"time"
			]
		], je = Object.fromEntries(Pe.map((function(e) {
			return [e[0], e[1]];
		}))), Ne = Object.fromEntries(Pe.map((function(e) {
			var t = _slicedToArray(e, 2), n = t[0];
			return [t[1], n];
		}))), Ye = Pe.map((function(e) {
			return _slicedToArray(e, 2)[1];
		})), Je = {
			day: Te,
			hour: 36e11,
			minute: 6e10,
			second: 1e9,
			millisecond: 1e6,
			microsecond: 1e3,
			nanosecond: 1
		}, Le = [
			"days",
			"hours",
			"microseconds",
			"milliseconds",
			"minutes",
			"months",
			"nanoseconds",
			"seconds",
			"weeks",
			"years"
		], Ze = Intl.DateTimeFormat, Ue = /* @__PURE__ */ new Map();
		function getIntlDateTimeFormatEnUsForTimeZone(e) {
			var t = ASCIILowercase(e), n = Ue.get(t);
			return void 0 === n && (n = new Ze("en-us", {
				timeZone: t,
				hour12: !1,
				era: "short",
				year: "numeric",
				month: "numeric",
				day: "numeric",
				hour: "numeric",
				minute: "numeric",
				second: "numeric"
			}), Ue.set(t, n)), n;
		}
		function IsTemporalInstant(e) {
			return HasSlot(e, v) && !HasSlot(e, _, T);
		}
		function IsTemporalDuration(e) {
			return HasSlot(e, O, b, k, E, B, R, G, M, A);
		}
		function IsTemporalDate(e) {
			return HasSlot(e, S);
		}
		function IsTemporalTime(e) {
			return HasSlot(e, y);
		}
		function IsTemporalDateTime(e) {
			return HasSlot(e, g);
		}
		function IsTemporalYearMonth(e) {
			return HasSlot(e, I);
		}
		function IsTemporalMonthDay(e) {
			return HasSlot(e, C);
		}
		function IsTemporalZonedDateTime(e) {
			return HasSlot(e, v, _, T);
		}
		function CheckReceiver(e, t) {
			if (!t(e)) throw new TypeError("invalid receiver: method called with the wrong type of this-object");
		}
		function RejectTemporalLikeObject(e) {
			if (HasSlot(e, T) || HasSlot(e, _)) throw new TypeError("with() does not support a calendar or timeZone property");
			if (IsTemporalTime(e)) throw new TypeError("with() does not accept Temporal.PlainTime, use withPlainTime() instead");
			if (void 0 !== e.calendar) throw new TypeError("with() does not support a calendar property");
			if (void 0 !== e.timeZone) throw new TypeError("with() does not support a timeZone property");
		}
		function FormatCalendarAnnotation(e, t) {
			return "never" === t || "auto" === t && "iso8601" === e ? "" : "[".concat("critical" === t ? "!" : "", "u-ca=").concat(e, "]");
		}
		function processAnnotations(e) {
			var t, n, r = !1;
			for (de.lastIndex = 0; n = de.exec(e);) {
				var a = n, o = a[1], i = a[2], u = a[3];
				if ("u-ca" === i) {
					if (void 0 === t) t = u, r = "!" === o;
					else if ("!" === o || r) throw new RangeError("Invalid annotations in ".concat(e, ": more than one u-ca present with critical flag"));
				} else if ("!" === o) throw new RangeError("Unrecognized annotation: !".concat(i, "=").concat(u));
			}
			return t;
		}
		function ParseISODateTime(e) {
			var t, n, r, a, o, i, u, s, l, c, d, m = me.exec(e);
			if (!m) throw new RangeError("invalid RFC 9557 string: ".concat(e));
			var h = processAnnotations(m[16]), f = m[1];
			if ("-000000" === f) throw new RangeError("invalid RFC 9557 string: ".concat(e));
			var p = +f, v = +(null !== (t = null !== (n = m[2]) && void 0 !== n ? n : m[4]) && void 0 !== t ? t : 1), D = +(null !== (r = null !== (a = m[3]) && void 0 !== a ? a : m[5]) && void 0 !== r ? r : 1), g = void 0 !== m[6], y = +(null !== (o = m[6]) && void 0 !== o ? o : 0), T = +(null !== (i = null !== (u = m[7]) && void 0 !== u ? u : m[10]) && void 0 !== i ? i : 0), S = +(null !== (s = null !== (l = m[8]) && void 0 !== l ? l : m[11]) && void 0 !== s ? s : 0);
			60 === S && (S = 59);
			var I, C = (null !== (c = null !== (d = m[9]) && void 0 !== d ? d : m[12]) && void 0 !== c ? c : "") + "000000000", _ = +C.slice(0, 3), O = +C.slice(3, 6), b = +C.slice(6, 9), w = !1;
			m[13] ? (I = void 0, w = !0) : m[14] && (I = m[14]);
			var k = m[15];
			return RejectDateTime(p, v, D, y, T, S, _, O, b), {
				year: p,
				month: v,
				day: D,
				time: g ? {
					hour: y,
					minute: T,
					second: S,
					millisecond: _,
					microsecond: O,
					nanosecond: b
				} : "start-of-day",
				tzAnnotation: k,
				offset: I,
				z: w,
				calendar: h
			};
		}
		function ParseTemporalTimeString(e) {
			var t, n, r, a, o, i, u, s = he.exec(e);
			if (s) {
				var l, c, d, m, h, f, p;
				u = processAnnotations(s[10]), t = +(null !== (l = s[1]) && void 0 !== l ? l : 0), n = +(null !== (c = null !== (d = s[2]) && void 0 !== d ? d : s[5]) && void 0 !== c ? c : 0), 60 == (r = +(null !== (m = null !== (h = s[3]) && void 0 !== h ? h : s[6]) && void 0 !== m ? m : 0)) && (r = 59);
				var v = (null !== (f = null !== (p = s[4]) && void 0 !== p ? p : s[7]) && void 0 !== f ? f : "") + "000000000";
				if (a = +v.slice(0, 3), o = +v.slice(3, 6), i = +v.slice(6, 9), s[8]) throw new RangeError("Z designator not supported for PlainTime");
			} else {
				var D, g, y = ParseISODateTime(e);
				if (D = y.time, g = y.z, u = y.calendar, "start-of-day" === D) throw new RangeError("time is missing in string: ".concat(e));
				if (g) throw new RangeError("Z designator not supported for PlainTime");
				var T = D;
				t = T.hour, n = T.minute, r = T.second, a = T.millisecond, o = T.microsecond, i = T.nanosecond;
			}
			if (RejectTime(t, n, r, a, o, i), /[tT ][0-9][0-9]/.test(e)) return {
				hour: t,
				minute: n,
				second: r,
				millisecond: a,
				microsecond: o,
				nanosecond: i,
				calendar: u
			};
			try {
				var S = ParseTemporalMonthDayString(e);
				RejectISODate(1972, S.month, S.day);
			} catch (s) {
				try {
					var I = ParseTemporalYearMonthString(e);
					RejectISODate(I.year, I.month, 1);
				} catch (e) {
					return {
						hour: t,
						minute: n,
						second: r,
						millisecond: a,
						microsecond: o,
						nanosecond: i,
						calendar: u
					};
				}
			}
			throw new RangeError("invalid RFC 9557 time-only string ".concat(e, "; may need a T prefix"));
		}
		function ParseTemporalYearMonthString(e) {
			var t, n, r, a, o = fe.exec(e);
			if (o) {
				r = processAnnotations(o[3]);
				var i = o[1];
				if ("-000000" === i) throw new RangeError("invalid RFC 9557 string: ".concat(e));
				if (t = +i, n = +o[2], a = 1, void 0 !== r && "iso8601" !== r) throw new RangeError("YYYY-MM format is only valid with iso8601 calendar");
			} else {
				var u = ParseISODateTime(e);
				if (t = u.year, n = u.month, r = u.calendar, a = u.day, u.z) throw new RangeError("Z designator not supported for PlainYearMonth");
			}
			return {
				year: t,
				month: n,
				calendar: r,
				referenceISODay: a
			};
		}
		function ParseTemporalMonthDayString(e) {
			var t, n, r, a, o = pe.exec(e);
			if (o) {
				if (r = processAnnotations(o[3]), t = +o[1], n = +o[2], void 0 !== r && "iso8601" !== r) throw new RangeError("MM-DD format is only valid with iso8601 calendar");
			} else {
				var i = ParseISODateTime(e);
				if (t = i.month, n = i.day, r = i.calendar, a = i.year, i.z) throw new RangeError("Z designator not supported for PlainMonthDay");
			}
			return {
				month: t,
				day: n,
				calendar: r,
				referenceISOYear: a
			};
		}
		var xe = new RegExp("^".concat(re.source, "$"), "i"), He = new RegExp("^".concat(/([+-])([01][0-9]|2[0-3])(?::?([0-5][0-9])?)?/.source, "$"));
		function throwBadTimeZoneStringError(e) {
			var t = Ke.test(e) ? "Seconds not allowed in offset time zone" : "Invalid time zone";
			throw new RangeError("".concat(t, ": ").concat(e));
		}
		function ParseTimeZoneIdentifier(e) {
			return xe.test(e) || throwBadTimeZoneStringError(e), He.test(e) ? { offsetMinutes: ParseDateTimeUTCOffset(e) / 6e10 } : { tzName: e };
		}
		function RegulateISODate(e, t, n, r) {
			var a = e, o = t, i = n;
			switch (r) {
				case "reject":
					RejectISODate(a, o, i);
					break;
				case "constrain":
					var u = ConstrainISODate(a, o, i);
					a = u.year, o = u.month, i = u.day;
			}
			return {
				year: a,
				month: o,
				day: i
			};
		}
		function RegulateTime(e, t, n, r, a, o, i) {
			var u = e, s = t, l = n, c = r, d = a, m = o;
			switch (i) {
				case "reject":
					RejectTime(u, s, l, c, d, m);
					break;
				case "constrain": u = ConstrainToRange(u, 0, 23), s = ConstrainToRange(s, 0, 59), l = ConstrainToRange(l, 0, 59), c = ConstrainToRange(c, 0, 999), d = ConstrainToRange(d, 0, 999), m = ConstrainToRange(m, 0, 999);
			}
			return {
				hour: u,
				minute: s,
				second: l,
				millisecond: c,
				microsecond: d,
				nanosecond: m
			};
		}
		function ToTemporalPartialDurationRecord(e) {
			if (!IsObject(e)) throw new TypeError("invalid duration-like");
			for (var t = {
				years: void 0,
				months: void 0,
				weeks: void 0,
				days: void 0,
				hours: void 0,
				minutes: void 0,
				seconds: void 0,
				milliseconds: void 0,
				microseconds: void 0,
				nanoseconds: void 0
			}, n = !1, r = 0; r < Le.length; r++) {
				var a = Le[r], o = e[a];
				void 0 !== o && (n = !0, t[a] = ToIntegerIfIntegral(o));
			}
			if (!n) throw new TypeError("invalid duration-like");
			return t;
		}
		function AdjustDateDurationRecord(e, t, n, r) {
			var a = e.years, o = e.months, i = e.weeks, u = e.days;
			return {
				years: a,
				months: null != r ? r : o,
				weeks: null != n ? n : i,
				days: null != t ? t : u
			};
		}
		function CombineISODateAndTimeRecord(e, t) {
			return {
				isoDate: e,
				time: t
			};
		}
		function GetTemporalOverflowOption(e) {
			return GetOption(e, "overflow", ["constrain", "reject"], "constrain");
		}
		function GetTemporalDisambiguationOption(e) {
			return GetOption(e, "disambiguation", [
				"compatible",
				"earlier",
				"later",
				"reject"
			], "compatible");
		}
		function GetRoundingModeOption(e, t) {
			return GetOption(e, "roundingMode", [
				"ceil",
				"floor",
				"expand",
				"trunc",
				"halfCeil",
				"halfFloor",
				"halfExpand",
				"halfTrunc",
				"halfEven"
			], t);
		}
		function GetTemporalOffsetOption(e, t) {
			return GetOption(e, "offset", [
				"prefer",
				"use",
				"ignore",
				"reject"
			], t);
		}
		function GetTemporalShowCalendarNameOption(e) {
			return GetOption(e, "calendarName", [
				"auto",
				"always",
				"never",
				"critical"
			], "auto");
		}
		function GetTemporalRoundingIncrementOption(e) {
			var t = e.roundingIncrement;
			if (void 0 === t) return 1;
			var n = ToIntegerWithTruncation(t);
			if (n < 1 || n > 1e9) throw new RangeError("roundingIncrement must be at least 1 and at most 1e9, not ".concat(t));
			return n;
		}
		function ValidateTemporalRoundingIncrement(e, t, n) {
			var r = n ? t : t - 1;
			if (e > r) throw new RangeError("roundingIncrement must be at least 1 and less than ".concat(r, ", not ").concat(e));
			if (t % e != 0) throw new RangeError("Rounding increment must divide evenly into ".concat(t));
		}
		function GetTemporalFractionalSecondDigitsOption(e) {
			var t = e.fractionalSecondDigits;
			if (void 0 === t) return "auto";
			if ("number" != typeof t) {
				if ("auto" !== ToString(t)) throw new RangeError("fractionalSecondDigits must be 'auto' or 0 through 9, not ".concat(t));
				return "auto";
			}
			var n = Math.floor(t);
			if (!Number.isFinite(n) || n < 0 || n > 9) throw new RangeError("fractionalSecondDigits must be 'auto' or 0 through 9, not ".concat(t));
			return n;
		}
		function ToSecondsStringPrecisionRecord(e, t) {
			switch (e) {
				case "minute": return {
					precision: "minute",
					unit: "minute",
					increment: 1
				};
				case "second": return {
					precision: 0,
					unit: "second",
					increment: 1
				};
				case "millisecond": return {
					precision: 3,
					unit: "millisecond",
					increment: 1
				};
				case "microsecond": return {
					precision: 6,
					unit: "microsecond",
					increment: 1
				};
				case "nanosecond": return {
					precision: 9,
					unit: "nanosecond",
					increment: 1
				};
			}
			switch (t) {
				case "auto": return {
					precision: t,
					unit: "nanosecond",
					increment: 1
				};
				case 0: return {
					precision: t,
					unit: "second",
					increment: 1
				};
				case 1:
				case 2:
				case 3: return {
					precision: t,
					unit: "millisecond",
					increment: Math.pow(10, 3 - t)
				};
				case 4:
				case 5:
				case 6: return {
					precision: t,
					unit: "microsecond",
					increment: Math.pow(10, 6 - t)
				};
				case 7:
				case 8:
				case 9: return {
					precision: t,
					unit: "nanosecond",
					increment: Math.pow(10, 9 - t)
				};
				default: throw new RangeError("fractionalSecondDigits must be 'auto' or 0 through 9, not ".concat(t));
			}
		}
		var We = Symbol("~required~");
		function GetTemporalUnitValuedOption(e, t, n, r) {
			for (var a = arguments.length > 4 && void 0 !== arguments[4] ? arguments[4] : [], o = [], i = 0; i < Pe.length; i++) {
				var u = Pe[i], s = u[1], l = u[2];
				"datetime" !== n && n !== l || o.push(s);
			}
			o = o.concat(a);
			var c = r;
			c === We ? c = void 0 : void 0 !== c && o.push(c);
			var d = [];
			d = d.concat(o);
			for (var m = 0; m < o.length; m++) {
				var f = Ne[o[m]];
				void 0 !== f && d.push(f);
			}
			var p = GetOption(e, t, d, c);
			if (void 0 === p && r === We) throw new RangeError("".concat(t, " is required"));
			return p && p in je ? je[p] : p;
		}
		function GetTemporalRelativeToOption(e) {
			var t = e.relativeTo;
			if (void 0 === t) return {};
			var n, r, a, o, i, u = "option", s = !1;
			if (IsObject(t)) {
				if (IsTemporalZonedDateTime(t)) return { zonedRelativeTo: t };
				if (IsTemporalDate(t)) return { plainRelativeTo: t };
				if (IsTemporalDateTime(t)) return { plainRelativeTo: CreateTemporalDate(GetSlot(t, g).isoDate, GetSlot(t, T)) };
				var l = PrepareCalendarFields(a = GetTemporalCalendarIdentifierWithISODefault(t), t, [
					"year",
					"month",
					"monthCode",
					"day"
				], [
					"hour",
					"minute",
					"second",
					"millisecond",
					"microsecond",
					"nanosecond",
					"offset",
					"timeZone"
				], []), c = InterpretTemporalDateTimeFields(a, l, "constrain");
				n = c.isoDate, r = c.time, i = l.offset, o = l.timeZone, void 0 === i && (u = "wall");
			} else {
				var d, m, h, f, p, v = ParseISODateTime(RequireString(t));
				if (h = v.year, f = v.month, p = v.day, r = v.time, a = v.calendar, d = v.tzAnnotation, i = v.offset, m = v.z, d) o = ToTemporalTimeZoneIdentifier(d), m ? u = "exact" : i || (u = "wall"), s = !0;
				else if (m) throw new RangeError("Z designator not supported for PlainDate relativeTo; either remove the Z or add a bracketed time zone");
				a || (a = "iso8601"), a = CanonicalizeCalendar(a), n = {
					year: h,
					month: f,
					day: p
				};
			}
			return void 0 === o ? { plainRelativeTo: CreateTemporalDate(n, a) } : { zonedRelativeTo: CreateTemporalZonedDateTime(InterpretISODateTimeOffset(n, r, u, "option" === u ? ParseDateTimeUTCOffset(i) : 0, o, "compatible", "reject", s), o, a) };
		}
		function DefaultTemporalLargestUnit(e) {
			return 0 !== GetSlot(e, O) ? "year" : 0 !== GetSlot(e, b) ? "month" : 0 !== GetSlot(e, w) ? "week" : 0 !== GetSlot(e, k) ? "day" : 0 !== GetSlot(e, E) ? "hour" : 0 !== GetSlot(e, B) ? "minute" : 0 !== GetSlot(e, R) ? "second" : 0 !== GetSlot(e, G) ? "millisecond" : 0 !== GetSlot(e, M) ? "microsecond" : "nanosecond";
		}
		function LargerOfTwoTemporalUnits(e, t) {
			return Ye.indexOf(e) > Ye.indexOf(t) ? t : e;
		}
		function IsCalendarUnit(e) {
			return "year" === e || "month" === e || "week" === e;
		}
		function TemporalUnitCategory(e) {
			return IsCalendarUnit(e) || "day" === e ? "date" : "time";
		}
		function calendarImplForID(e) {
			return GetIntrinsic("%calendarImpl%")(e);
		}
		function calendarImplForObj(e) {
			return GetIntrinsic("%calendarImpl%")(GetSlot(e, T));
		}
		function ISODateToFields(e, t) {
			var n = arguments.length > 2 && void 0 !== arguments[2] ? arguments[2] : "date", r = Object.create(null), a = calendarImplForID(e).isoToDate(t, {
				year: !0,
				monthCode: !0,
				day: !0
			});
			return r.monthCode = a.monthCode, "month-day" !== n && "date" !== n || (r.day = a.day), "year-month" !== n && "date" !== n || (r.year = a.year), r;
		}
		function PrepareCalendarFields(e, t, n, r, a) {
			var o = calendarImplForID(e).extraFields(n), i = n.concat(r, o), u = Object.create(null), s = !1;
			i.sort();
			for (var l = 0; l < i.length; l++) {
				var c = i[l], d = t[c];
				if (void 0 !== d) s = !0, u[c] = (0, Me[c])(d);
				else if ("partial" !== a) {
					if (a.includes(c)) throw new TypeError("required property '".concat(c, "' missing or undefined"));
					u[c] = Ae[c];
				}
			}
			if ("partial" === a && !s) throw new TypeError("no supported properties found");
			return u;
		}
		function ToTemporalTimeRecord(e) {
			for (var t = arguments.length > 1 && void 0 !== arguments[1] ? arguments[1] : "complete", n = [
				"hour",
				"microsecond",
				"millisecond",
				"minute",
				"nanosecond",
				"second"
			], r = !1, a = Object.create(null), o = 0; o < n.length; o++) {
				var i = n[o], u = e[i];
				void 0 !== u ? (a[i] = ToIntegerWithTruncation(u), r = !0) : "complete" === t && (a[i] = 0);
			}
			if (!r) throw new TypeError("invalid time-like");
			return a;
		}
		function ToTemporalDate(e, t) {
			if (IsObject(e)) {
				if (IsTemporalDate(e)) return GetTemporalOverflowOption(GetOptionsObject(t)), CreateTemporalDate(GetSlot(e, D), GetSlot(e, T));
				if (IsTemporalZonedDateTime(e)) {
					var n = GetISODateTimeFor(GetSlot(e, _), GetSlot(e, v));
					return GetTemporalOverflowOption(GetOptionsObject(t)), CreateTemporalDate(n.isoDate, GetSlot(e, T));
				}
				if (IsTemporalDateTime(e)) return GetTemporalOverflowOption(GetOptionsObject(t)), CreateTemporalDate(GetSlot(e, g).isoDate, GetSlot(e, T));
				var r = GetTemporalCalendarIdentifierWithISODefault(e);
				return CreateTemporalDate(CalendarDateFromFields(r, PrepareCalendarFields(r, e, [
					"year",
					"month",
					"monthCode",
					"day"
				], [], []), GetTemporalOverflowOption(GetOptionsObject(t))), r);
			}
			var a = function ParseTemporalDateString(e) {
				return ParseISODateTime(e);
			}(RequireString(e)), o = a.year, i = a.month, u = a.day, s = a.calendar;
			if (a.z) throw new RangeError("Z designator not supported for PlainDate");
			return s || (s = "iso8601"), s = CanonicalizeCalendar(s), GetTemporalOverflowOption(GetOptionsObject(t)), CreateTemporalDate({
				year: o,
				month: i,
				day: u
			}, s);
		}
		function InterpretTemporalDateTimeFields(e, t, n) {
			return CombineISODateAndTimeRecord(CalendarDateFromFields(e, t, n), RegulateTime(t.hour, t.minute, t.second, t.millisecond, t.microsecond, t.nanosecond, n));
		}
		function ToTemporalDateTime(e, t) {
			var n, r, a;
			if (IsObject(e)) {
				if (IsTemporalDateTime(e)) return GetTemporalOverflowOption(GetOptionsObject(t)), CreateTemporalDateTime(GetSlot(e, g), GetSlot(e, T));
				if (IsTemporalZonedDateTime(e)) {
					var o = GetISODateTimeFor(GetSlot(e, _), GetSlot(e, v));
					return GetTemporalOverflowOption(GetOptionsObject(t)), CreateTemporalDateTime(o, GetSlot(e, T));
				}
				if (IsTemporalDate(e)) return GetTemporalOverflowOption(GetOptionsObject(t)), CreateTemporalDateTime(CombineISODateAndTimeRecord(GetSlot(e, D), {
					deltaDays: 0,
					hour: 0,
					minute: 0,
					second: 0,
					millisecond: 0,
					microsecond: 0,
					nanosecond: 0
				}), GetSlot(e, T));
				var i = InterpretTemporalDateTimeFields(a = GetTemporalCalendarIdentifierWithISODefault(e), PrepareCalendarFields(a, e, [
					"year",
					"month",
					"monthCode",
					"day"
				], [
					"hour",
					"minute",
					"second",
					"millisecond",
					"microsecond",
					"nanosecond"
				], []), GetTemporalOverflowOption(GetOptionsObject(t)));
				n = i.isoDate, r = i.time;
			} else {
				var u, s, l, c = function ParseTemporalDateTimeString(e) {
					return ParseISODateTime(e);
				}(RequireString(e));
				if (u = c.year, s = c.month, l = c.day, r = c.time, a = c.calendar, c.z) throw new RangeError("Z designator not supported for PlainDateTime");
				"start-of-day" === r && (r = {
					deltaDays: 0,
					hour: 0,
					minute: 0,
					second: 0,
					millisecond: 0,
					microsecond: 0,
					nanosecond: 0
				}), RejectDateTime(u, s, l, r.hour, r.minute, r.second, r.millisecond, r.microsecond, r.nanosecond), a || (a = "iso8601"), a = CanonicalizeCalendar(a), GetTemporalOverflowOption(GetOptionsObject(t)), n = {
					year: u,
					month: s,
					day: l
				};
			}
			return CreateTemporalDateTime(CombineISODateAndTimeRecord(n, r), a);
		}
		function ToTemporalDuration(e) {
			var t = GetIntrinsic("%Temporal.Duration%");
			if (IsTemporalDuration(e)) return new t(GetSlot(e, O), GetSlot(e, b), GetSlot(e, w), GetSlot(e, k), GetSlot(e, E), GetSlot(e, B), GetSlot(e, R), GetSlot(e, G), GetSlot(e, M), GetSlot(e, A));
			if (!IsObject(e)) return function ParseTemporalDurationString(e) {
				var t = function ParseTemporalDurationStringRaw(e) {
					var t = ge.exec(e);
					if (!t) throw new RangeError("invalid duration: ".concat(e));
					if (t.every((function(e, t) {
						return t < 2 || void 0 === e;
					}))) throw new RangeError("invalid duration: ".concat(e));
					var n = "-" === t[1] ? -1 : 1, r = void 0 === t[2] ? 0 : ToIntegerWithTruncation(t[2]) * n, a = void 0 === t[3] ? 0 : ToIntegerWithTruncation(t[3]) * n, o = void 0 === t[4] ? 0 : ToIntegerWithTruncation(t[4]) * n, i = void 0 === t[5] ? 0 : ToIntegerWithTruncation(t[5]) * n, u = void 0 === t[6] ? 0 : ToIntegerWithTruncation(t[6]) * n, s = t[7], l = t[8], c = t[9], d = t[10], m = t[11], h = 0, f = 0, p = 0;
					if (void 0 !== s) {
						var v, D, g;
						if (null !== (v = null !== (D = null !== (g = null != l ? l : c) && void 0 !== g ? g : d) && void 0 !== D ? D : m) && void 0 !== v && v) throw new RangeError("only the smallest unit can be fractional");
						p = 3600 * ToIntegerWithTruncation((s + "000000000").slice(0, 9)) * n;
					} else if (h = void 0 === l ? 0 : ToIntegerWithTruncation(l) * n, void 0 !== c) {
						var y;
						if (null !== (y = null != d ? d : m) && void 0 !== y && y) throw new RangeError("only the smallest unit can be fractional");
						p = 60 * ToIntegerWithTruncation((c + "000000000").slice(0, 9)) * n;
					} else f = void 0 === d ? 0 : ToIntegerWithTruncation(d) * n, void 0 !== m && (p = ToIntegerWithTruncation((m + "000000000").slice(0, 9)) * n);
					var T = p % 1e3, S = Math.trunc(p / 1e3) % 1e3, I = Math.trunc(p / 1e6) % 1e3;
					return f += Math.trunc(p / 1e9) % 60, RejectDuration(r, a, o, i, u, h += Math.trunc(p / 6e10), f, I, S, T), {
						years: r,
						months: a,
						weeks: o,
						days: i,
						hours: u,
						minutes: h,
						seconds: f,
						milliseconds: I,
						microseconds: S,
						nanoseconds: T
					};
				}(e), n = t.years, r = t.months, a = t.weeks, o = t.days, i = t.hours, u = t.minutes, s = t.seconds, l = t.milliseconds, c = t.microseconds, d = t.nanoseconds;
				return new (GetIntrinsic("%Temporal.Duration%"))(n, r, a, o, i, u, s, l, c, d);
			}(RequireString(e));
			for (var n = {
				years: 0,
				months: 0,
				weeks: 0,
				days: 0,
				hours: 0,
				minutes: 0,
				seconds: 0,
				milliseconds: 0,
				microseconds: 0,
				nanoseconds: 0
			}, r = ToTemporalPartialDurationRecord(e), a = 0; a < Le.length; a++) {
				var o = Le[a], i = r[o];
				void 0 !== i && (n[o] = i);
			}
			return new t(n.years, n.months, n.weeks, n.days, n.hours, n.minutes, n.seconds, n.milliseconds, n.microseconds, n.nanoseconds);
		}
		function ToTemporalInstant(e) {
			var t;
			if (IsObject(e)) {
				if (IsTemporalInstant(e) || IsTemporalZonedDateTime(e)) return CreateTemporalInstant(GetSlot(e, v));
				t = ToPrimitive(e);
			} else t = e;
			var n = function ParseTemporalInstantString(e) {
				var t = ParseISODateTime(e);
				if (!t.z && !t.offset) throw new RangeError("Temporal.Instant requires a time zone offset");
				return t;
			}(RequireString(t)), r = n.year, a = n.month, o = n.day, i = n.time, u = n.offset, s = n.z, l = "start-of-day" === i ? {} : i, c = l.hour, d = void 0 === c ? 0 : c, m = l.minute, h = void 0 === m ? 0 : m, f = l.second, p = void 0 === f ? 0 : f, D = l.millisecond, g = void 0 === D ? 0 : D, y = l.microsecond, T = void 0 === y ? 0 : y, S = l.nanosecond, I = BalanceISODateTime(r, a, o, d, h, p, g, T, (void 0 === S ? 0 : S) - (s ? 0 : ParseDateTimeUTCOffset(u)));
			return CheckISODaysRange(I.isoDate), CreateTemporalInstant(GetUTCEpochNanoseconds(I));
		}
		function ToTemporalMonthDay(e, t) {
			var n;
			if (IsObject(e)) return IsTemporalMonthDay(e) ? (GetTemporalOverflowOption(GetOptionsObject(t)), CreateTemporalMonthDay(GetSlot(e, D), GetSlot(e, T))) : (HasSlot(e, T) ? n = GetSlot(e, T) : (void 0 === (n = e.calendar) && (n = "iso8601"), n = ToTemporalCalendarIdentifier(n)), CreateTemporalMonthDay(CalendarMonthDayFromFields(n, PrepareCalendarFields(n, e, [
				"year",
				"month",
				"monthCode",
				"day"
			], [], []), GetTemporalOverflowOption(GetOptionsObject(t))), n));
			var r = ParseTemporalMonthDayString(RequireString(e)), a = r.month, o = r.day, i = r.referenceISOYear, u = r.calendar;
			if (void 0 === u && (u = "iso8601"), u = CanonicalizeCalendar(u), GetTemporalOverflowOption(GetOptionsObject(t)), "iso8601" === u) return CreateTemporalMonthDay({
				year: 1972,
				month: a,
				day: o
			}, u);
			var s = {
				year: i,
				month: a,
				day: o
			};
			return RejectDateRange(s), CreateTemporalMonthDay(s = CalendarMonthDayFromFields(u, ISODateToFields(u, s, "month-day"), "constrain"), u);
		}
		function ToTemporalTime(e, t) {
			var n;
			if (IsObject(e)) {
				if (IsTemporalTime(e)) return GetTemporalOverflowOption(GetOptionsObject(t)), CreateTemporalTime(GetSlot(e, y));
				if (IsTemporalDateTime(e)) return GetTemporalOverflowOption(GetOptionsObject(t)), CreateTemporalTime(GetSlot(e, g).time);
				if (IsTemporalZonedDateTime(e)) {
					var r = GetISODateTimeFor(GetSlot(e, _), GetSlot(e, v));
					return GetTemporalOverflowOption(GetOptionsObject(t)), CreateTemporalTime(r.time);
				}
				var a = ToTemporalTimeRecord(e);
				n = RegulateTime(a.hour, a.minute, a.second, a.millisecond, a.microsecond, a.nanosecond, GetTemporalOverflowOption(GetOptionsObject(t)));
			} else n = ParseTemporalTimeString(RequireString(e)), GetTemporalOverflowOption(GetOptionsObject(t));
			return CreateTemporalTime(n);
		}
		function ToTimeRecordOrMidnight(e) {
			return void 0 === e ? {
				deltaDays: 0,
				hour: 0,
				minute: 0,
				second: 0,
				millisecond: 0,
				microsecond: 0,
				nanosecond: 0
			} : GetSlot(ToTemporalTime(e), y);
		}
		function ToTemporalYearMonth(e, t) {
			if (IsObject(e)) {
				if (IsTemporalYearMonth(e)) return GetTemporalOverflowOption(GetOptionsObject(t)), CreateTemporalYearMonth(GetSlot(e, D), GetSlot(e, T));
				var n = GetTemporalCalendarIdentifierWithISODefault(e);
				return CreateTemporalYearMonth(CalendarYearMonthFromFields(n, PrepareCalendarFields(n, e, [
					"year",
					"month",
					"monthCode"
				], [], []), GetTemporalOverflowOption(GetOptionsObject(t))), n);
			}
			var r = ParseTemporalYearMonthString(RequireString(e)), a = r.year, o = r.month, i = r.referenceISODay, u = r.calendar;
			void 0 === u && (u = "iso8601"), u = CanonicalizeCalendar(u), GetTemporalOverflowOption(GetOptionsObject(t));
			var s = {
				year: a,
				month: o,
				day: i
			};
			return RejectYearMonthRange(s), CreateTemporalYearMonth(s = CalendarYearMonthFromFields(u, ISODateToFields(u, s, "year-month"), "constrain"), u);
		}
		function InterpretISODateTimeOffset(e, n, r, a, o, i, u, s) {
			if ("start-of-day" === n) return GetStartOfDay(o, e);
			var l = CombineISODateAndTimeRecord(e, n);
			if ("wall" === r || "ignore" === u) return GetEpochNanosecondsFor(o, l, i);
			if ("exact" === r || "use" === u) {
				var c = BalanceISODateTime(e.year, e.month, e.day, n.hour, n.minute, n.second, n.millisecond, n.microsecond, n.nanosecond - a);
				CheckISODaysRange(c.isoDate);
				var d = GetUTCEpochNanoseconds(c);
				return ValidateEpochNanoseconds(d), d;
			}
			CheckISODaysRange(e);
			for (var m = GetUTCEpochNanoseconds(l), h = GetPossibleEpochNanoseconds(o, l), f = 0; f < h.length; f++) {
				var p = h[f], v = t.toNumber(t.subtract(m, p)), D = RoundNumberToIncrement(v, 6e10, "halfExpand");
				if (v === a || s && D === a) return p;
			}
			if ("reject" === u) {
				var g = FormatUTCOffsetNanoseconds(a), y = ISODateTimeToString(l, "iso8601", "auto");
				throw new RangeError("Offset ".concat(g, " is invalid for ").concat(y, " in ").concat(o));
			}
			return DisambiguatePossibleEpochNanoseconds(h, o, l, i);
		}
		function ToTemporalZonedDateTime(e, t) {
			var n, r, a, o, i, u, s, l = !1, c = "option";
			if (IsObject(e)) {
				if (IsTemporalZonedDateTime(e)) {
					var d = GetOptionsObject(t);
					return GetTemporalDisambiguationOption(d), GetTemporalOffsetOption(d, "reject"), GetTemporalOverflowOption(d), CreateTemporalZonedDateTime(GetSlot(e, v), GetSlot(e, _), GetSlot(e, T));
				}
				var m = PrepareCalendarFields(i = GetTemporalCalendarIdentifierWithISODefault(e), e, [
					"year",
					"month",
					"monthCode",
					"day"
				], [
					"hour",
					"minute",
					"second",
					"millisecond",
					"microsecond",
					"nanosecond",
					"offset",
					"timeZone"
				], ["timeZone"]);
				o = m.offset, a = m.timeZone, void 0 === o && (c = "wall");
				var h = GetOptionsObject(t);
				u = GetTemporalDisambiguationOption(h), s = GetTemporalOffsetOption(h, "reject");
				var f = InterpretTemporalDateTimeFields(i, m, GetTemporalOverflowOption(h));
				n = f.isoDate, r = f.time;
			} else {
				var p, D, g, y, S, I = function ParseTemporalZonedDateTimeString(e) {
					var t = ParseISODateTime(e);
					if (!t.tzAnnotation) throw new RangeError("Temporal.ZonedDateTime requires a time zone ID in brackets");
					return t;
				}(RequireString(e));
				g = I.year, y = I.month, S = I.day, r = I.time, p = I.tzAnnotation, o = I.offset, D = I.z, i = I.calendar, a = ToTemporalTimeZoneIdentifier(p), D ? c = "exact" : o || (c = "wall"), i || (i = "iso8601"), i = CanonicalizeCalendar(i), l = !0;
				var C = GetOptionsObject(t);
				u = GetTemporalDisambiguationOption(C), s = GetTemporalOffsetOption(C, "reject"), GetTemporalOverflowOption(C), n = {
					year: g,
					month: y,
					day: S
				};
			}
			var O = 0;
			return "option" === c && (O = ParseDateTimeUTCOffset(o)), CreateTemporalZonedDateTime(InterpretISODateTimeOffset(n, r, c, O, a, u, s, l), a, i);
		}
		function CreateTemporalDateSlots(e, t, n) {
			RejectDateRange(t), Q(e), SetSlot(e, D, t), SetSlot(e, T, n), SetSlot(e, S, !0);
		}
		function CreateTemporalDate(e, t) {
			var n = GetIntrinsic("%Temporal.PlainDate%"), r = Object.create(n.prototype);
			return CreateTemporalDateSlots(r, e, t), r;
		}
		function CreateTemporalDateTimeSlots(e, t, n) {
			RejectDateTimeRange(t), Q(e), SetSlot(e, g, t), SetSlot(e, T, n);
		}
		function CreateTemporalDateTime(e, t) {
			var n = GetIntrinsic("%Temporal.PlainDateTime%"), r = Object.create(n.prototype);
			return CreateTemporalDateTimeSlots(r, e, t), r;
		}
		function CreateTemporalMonthDaySlots(e, t, n) {
			RejectDateRange(t), Q(e), SetSlot(e, D, t), SetSlot(e, T, n), SetSlot(e, C, !0);
		}
		function CreateTemporalMonthDay(e, t) {
			var n = GetIntrinsic("%Temporal.PlainMonthDay%"), r = Object.create(n.prototype);
			return CreateTemporalMonthDaySlots(r, e, t), r;
		}
		function CreateTemporalTimeSlots(e, t) {
			Q(e), SetSlot(e, y, t);
		}
		function CreateTemporalTime(e) {
			var t = GetIntrinsic("%Temporal.PlainTime%"), n = Object.create(t.prototype);
			return CreateTemporalTimeSlots(n, e), n;
		}
		function CreateTemporalYearMonthSlots(e, t, n) {
			RejectYearMonthRange(t), Q(e), SetSlot(e, D, t), SetSlot(e, T, n), SetSlot(e, I, !0);
		}
		function CreateTemporalYearMonth(e, t) {
			var n = GetIntrinsic("%Temporal.PlainYearMonth%"), r = Object.create(n.prototype);
			return CreateTemporalYearMonthSlots(r, e, t), r;
		}
		function CreateTemporalInstantSlots(e, t) {
			ValidateEpochNanoseconds(t), Q(e), SetSlot(e, v, t);
		}
		function CreateTemporalInstant(e) {
			var t = GetIntrinsic("%Temporal.Instant%"), n = Object.create(t.prototype);
			return CreateTemporalInstantSlots(n, e), n;
		}
		function CreateTemporalZonedDateTimeSlots(e, t, n, r) {
			ValidateEpochNanoseconds(t), Q(e), SetSlot(e, v, t), SetSlot(e, _, n), SetSlot(e, T, r);
		}
		function CreateTemporalZonedDateTime(e, t) {
			var n = arguments.length > 2 && void 0 !== arguments[2] ? arguments[2] : "iso8601", r = GetIntrinsic("%Temporal.ZonedDateTime%"), a = Object.create(r.prototype);
			return CreateTemporalZonedDateTimeSlots(a, e, t, n), a;
		}
		function CalendarFieldKeysPresent(e) {
			return Ge.filter((function(t) {
				return void 0 !== e[t];
			}));
		}
		function CalendarMergeFields(e, t, n) {
			for (var r = CalendarFieldKeysPresent(n), a = calendarImplForID(e).fieldKeysToIgnore(r), o = Object.create(null), i = CalendarFieldKeysPresent(t), u = 0; u < Ge.length; u++) {
				var s = void 0, l = Ge[u];
				i.includes(l) && !a.includes(l) && (s = t[l]), r.includes(l) && (s = n[l]), void 0 !== s && (o[l] = s);
			}
			return o;
		}
		function CalendarDateAdd(e, t, n, r) {
			var a = calendarImplForID(e).dateAdd(t, n, r);
			return RejectDateRange(a), a;
		}
		function CalendarDateUntil(e, t, n, r) {
			return calendarImplForID(e).dateUntil(t, n, r);
		}
		function ToTemporalCalendarIdentifier(e) {
			if (IsObject(e) && HasSlot(e, T)) return GetSlot(e, T);
			var t, n = RequireString(e);
			try {
				return CanonicalizeCalendar(n);
			} catch (e) {}
			try {
				t = ParseISODateTime(n).calendar;
			} catch (e) {
				try {
					t = ParseTemporalTimeString(n).calendar;
				} catch (e) {
					try {
						t = ParseTemporalYearMonthString(n).calendar;
					} catch (e) {
						t = ParseTemporalMonthDayString(n).calendar;
					}
				}
			}
			return t || (t = "iso8601"), CanonicalizeCalendar(t);
		}
		function GetTemporalCalendarIdentifierWithISODefault(e) {
			if (HasSlot(e, T)) return GetSlot(e, T);
			var t = e.calendar;
			return void 0 === t ? "iso8601" : ToTemporalCalendarIdentifier(t);
		}
		function CalendarEquals(e, t) {
			return CanonicalizeCalendar(e) === CanonicalizeCalendar(t);
		}
		function CalendarDateFromFields(e, t, n) {
			var r = calendarImplForID(e);
			r.resolveFields(t, "date");
			var a = r.dateToISO(t, n);
			return RejectDateRange(a), a;
		}
		function CalendarYearMonthFromFields(e, t, n) {
			var r = calendarImplForID(e);
			r.resolveFields(t, "year-month"), t.day = 1;
			var a = r.dateToISO(t, n);
			return RejectYearMonthRange(a), a;
		}
		function CalendarMonthDayFromFields(e, t, n) {
			var r = calendarImplForID(e);
			r.resolveFields(t, "month-day");
			var a = r.monthDayToISOReferenceDate(t, n);
			return RejectDateRange(a), a;
		}
		function ToTemporalTimeZoneIdentifier(e) {
			if (IsObject(e) && IsTemporalZonedDateTime(e)) return GetSlot(e, _);
			var t = RequireString(e);
			if ("UTC" === t) return "UTC";
			var n = function ParseTemporalTimeZoneString(e) {
				var t = function ParseTemporalTimeZoneStringRaw(e) {
					if (xe.test(e)) return {
						tzAnnotation: e,
						offset: void 0,
						z: !1
					};
					try {
						var t = ParseISODateTime(e), n = t.tzAnnotation, r = t.offset, a = t.z;
						if (a || n || r) return {
							tzAnnotation: n,
							offset: r,
							z: a
						};
					} catch (e) {}
					throwBadTimeZoneStringError(e);
				}(e), n = t.tzAnnotation, r = t.offset, a = t.z;
				return n ? ParseTimeZoneIdentifier(n) : a ? ParseTimeZoneIdentifier("UTC") : r ? ParseTimeZoneIdentifier(r) : void 0;
			}(t), r = n.tzName, a = n.offsetMinutes;
			if (void 0 !== a) return FormatOffsetTimeZoneIdentifier(a);
			var o = GetAvailableNamedTimeZoneIdentifier(r);
			if (!o) throw new RangeError("Unrecognized time zone ".concat(r));
			return o.identifier;
		}
		function TimeZoneEquals(e, t) {
			if (e === t) return !0;
			var n = ParseTimeZoneIdentifier(e).offsetMinutes, r = ParseTimeZoneIdentifier(t).offsetMinutes;
			if (void 0 === n && void 0 === r) {
				var a = GetAvailableNamedTimeZoneIdentifier(t);
				if (!a) return !1;
				var o = GetAvailableNamedTimeZoneIdentifier(e);
				return !!o && o.primaryIdentifier === a.primaryIdentifier;
			}
			return n === r;
		}
		function GetOffsetNanosecondsFor(e, t) {
			var n = ParseTimeZoneIdentifier(e).offsetMinutes;
			return void 0 !== n ? 6e10 * n : GetNamedTimeZoneOffsetNanoseconds(e, t);
		}
		function FormatUTCOffsetNanoseconds(e) {
			var t = e < 0 ? "-" : "+", n = Math.abs(e), r = Math.floor(n / 36e11), a = Math.floor(n / 6e10) % 60, o = Math.floor(n / 1e9) % 60, i = n % 1e9, u = FormatTimeString(r, a, o, i, 0 === o && 0 === i ? "minute" : "auto");
			return "".concat(t).concat(u);
		}
		function GetISODateTimeFor(e, t) {
			var n = GetOffsetNanosecondsFor(e, t), r = GetISOPartsFromEpoch(t), a = r.isoDate, o = a.year, i = a.month, u = a.day, s = r.time;
			return BalanceISODateTime(o, i, u, s.hour, s.minute, s.second, s.millisecond, s.microsecond, s.nanosecond + n);
		}
		function GetEpochNanosecondsFor(e, t, n) {
			return DisambiguatePossibleEpochNanoseconds(GetPossibleEpochNanoseconds(e, t), e, t, n);
		}
		function DisambiguatePossibleEpochNanoseconds(e, n, r, a) {
			var o = e.length;
			if (1 === o) return e[0];
			if (o) switch (a) {
				case "compatible":
				case "earlier": return e[0];
				case "later": return e[o - 1];
				case "reject": throw new RangeError("multiple instants found");
			}
			if ("reject" === a) throw new RangeError("multiple instants found");
			var i = GetUTCEpochNanoseconds(r), u = t.subtract(i, p);
			ValidateEpochNanoseconds(u);
			var s = GetOffsetNanosecondsFor(n, u), l = t.add(i, p);
			ValidateEpochNanoseconds(l);
			var c = GetOffsetNanosecondsFor(n, l) - s;
			switch (a) {
				case "earlier":
					var d = te.fromComponents(0, 0, 0, 0, 0, -c), m = AddTime(r.time, d);
					return GetPossibleEpochNanoseconds(n, CombineISODateAndTimeRecord(BalanceISODate(r.isoDate.year, r.isoDate.month, r.isoDate.day + m.deltaDays), m))[0];
				case "compatible":
				case "later":
					var h = te.fromComponents(0, 0, 0, 0, 0, c), f = AddTime(r.time, h), v = GetPossibleEpochNanoseconds(n, CombineISODateAndTimeRecord(BalanceISODate(r.isoDate.year, r.isoDate.month, r.isoDate.day + f.deltaDays), f));
					return v[v.length - 1];
			}
		}
		function GetPossibleEpochNanoseconds(e, n) {
			if ("UTC" === e) return CheckISODaysRange(n.isoDate), [GetUTCEpochNanoseconds(n)];
			var r = ParseTimeZoneIdentifier(e).offsetMinutes;
			if (void 0 !== r) {
				var a = BalanceISODateTime(n.isoDate.year, n.isoDate.month, n.isoDate.day, n.time.hour, n.time.minute - r, n.time.second, n.time.millisecond, n.time.microsecond, n.time.nanosecond);
				CheckISODaysRange(a.isoDate);
				var o = GetUTCEpochNanoseconds(a);
				return ValidateEpochNanoseconds(o), [o];
			}
			return CheckISODaysRange(n.isoDate), function GetNamedTimeZoneEpochNanoseconds(e, n) {
				var r = GetUTCEpochNanoseconds(n), a = t.subtract(r, p);
				t.lessThan(a, _e) && (a = r);
				var o = t.add(r, p);
				t.greaterThan(o, Ce) && (o = r);
				var i = GetNamedTimeZoneOffsetNanoseconds(e, a), u = GetNamedTimeZoneOffsetNanoseconds(e, o);
				return (i === u ? [i] : [i, u]).map((function(a) {
					var o = t.subtract(r, t.BigInt(a));
					if (0 === CompareISODateTime(n, function GetNamedTimeZoneDateTimeParts(e, t) {
						var n = GetISOPartsFromEpoch(t), r = n.epochMilliseconds, a = n.time, o = a.millisecond, i = a.microsecond, u = a.nanosecond, s = GetFormatterParts(e, r);
						return BalanceISODateTime(s.year, s.month, s.day, s.hour, s.minute, s.second, o, i, u);
					}(e, o))) return ValidateEpochNanoseconds(o), o;
				})).filter((function(e) {
					return void 0 !== e;
				}));
			}(e, n);
		}
		function GetStartOfDay(e, n) {
			var r = CombineISODateAndTimeRecord(n, {
				deltaDays: 0,
				hour: 0,
				minute: 0,
				second: 0,
				millisecond: 0,
				microsecond: 0,
				nanosecond: 0
			}), a = GetPossibleEpochNanoseconds(e, r);
			if (a.length) return a[0];
			var o = GetUTCEpochNanoseconds(r), i = t.subtract(o, p);
			return ValidateEpochNanoseconds(i), GetNamedTimeZoneNextTransition(e, i);
		}
		function ISOYearString(e) {
			return e < 0 || e > 9999 ? (e < 0 ? "-" : "+") + ToZeroPaddedDecimalString(Math.abs(e), 6) : ToZeroPaddedDecimalString(e, 4);
		}
		function ISODateTimePartString(e) {
			return ToZeroPaddedDecimalString(e, 2);
		}
		function FormatFractionalSeconds(e, t) {
			var n;
			if ("auto" === t) {
				if (0 === e) return "";
				n = ToZeroPaddedDecimalString(e, 9).replace(/0+$/, "");
			} else {
				if (0 === t) return "";
				n = ToZeroPaddedDecimalString(e, 9).slice(0, t);
			}
			return ".".concat(n);
		}
		function FormatTimeString(e, t, n, r, a) {
			var o = "".concat(ISODateTimePartString(e), ":").concat(ISODateTimePartString(t));
			return "minute" === a ? o : (o += ":".concat(ISODateTimePartString(n)), o += FormatFractionalSeconds(r, a));
		}
		function TemporalInstantToString(e, t, n) {
			var r = t;
			void 0 === r && (r = "UTC");
			var a = GetSlot(e, v), o = ISODateTimeToString(GetISODateTimeFor(r, a), "iso8601", n, "never"), i = "Z";
			return void 0 !== t && (i = FormatDateTimeUTCOffsetRounded(GetOffsetNanosecondsFor(r, a))), "".concat(o).concat(i);
		}
		function TemporalDurationToString(e, t) {
			var n = GetSlot(e, O), r = GetSlot(e, b), a = GetSlot(e, w), o = GetSlot(e, k), i = GetSlot(e, E), u = GetSlot(e, B), s = DurationSign(e), l = "";
			0 !== n && (l += "".concat(Math.abs(n), "Y")), 0 !== r && (l += "".concat(Math.abs(r), "M")), 0 !== a && (l += "".concat(Math.abs(a), "W")), 0 !== o && (l += "".concat(Math.abs(o), "D"));
			var c = "";
			0 !== i && (c += "".concat(Math.abs(i), "H")), 0 !== u && (c += "".concat(Math.abs(u), "M"));
			var d = te.fromComponents(0, 0, GetSlot(e, R), GetSlot(e, G), GetSlot(e, M), GetSlot(e, A));
			if (!d.isZero() || [
				"second",
				"millisecond",
				"microsecond",
				"nanosecond"
			].includes(DefaultTemporalLargestUnit(e)) || "auto" !== t) {
				var m = Math.abs(d.sec), h = FormatFractionalSeconds(Math.abs(d.subsec), t);
				c += "".concat(m).concat(h, "S");
			}
			var f = "".concat(s < 0 ? "-" : "", "P").concat(l);
			return c && (f = "".concat(f, "T").concat(c)), f;
		}
		function TemporalDateToString(e) {
			var t = arguments.length > 1 && void 0 !== arguments[1] ? arguments[1] : "auto", n = GetSlot(e, D), r = n.year, a = n.month, o = n.day, i = ISOYearString(r), u = ISODateTimePartString(a), s = ISODateTimePartString(o), l = FormatCalendarAnnotation(GetSlot(e, T), t);
			return "".concat(i, "-").concat(u, "-").concat(s).concat(l);
		}
		function TimeRecordToString(e, t) {
			return FormatTimeString(e.hour, e.minute, e.second, 1e6 * e.millisecond + 1e3 * e.microsecond + e.nanosecond, t);
		}
		function ISODateTimeToString(e, t, n) {
			var r = arguments.length > 3 && void 0 !== arguments[3] ? arguments[3] : "auto", a = e.isoDate, o = a.year, i = a.month, u = a.day, s = e.time, l = s.hour, c = s.minute, d = s.second, m = s.millisecond, h = s.microsecond, f = s.nanosecond, p = ISOYearString(o), v = ISODateTimePartString(i), D = ISODateTimePartString(u), g = FormatTimeString(l, c, d, 1e6 * m + 1e3 * h + f, n), y = FormatCalendarAnnotation(t, r);
			return "".concat(p, "-").concat(v, "-").concat(D, "T").concat(g).concat(y);
		}
		function TemporalMonthDayToString(e) {
			var t = arguments.length > 1 && void 0 !== arguments[1] ? arguments[1] : "auto", n = GetSlot(e, D), r = n.year, a = n.month, o = n.day, i = ISODateTimePartString(a), u = ISODateTimePartString(o), s = "".concat(i, "-").concat(u), l = GetSlot(e, T);
			if ("always" === t || "critical" === t || "iso8601" !== l) {
				var c = ISOYearString(r);
				s = "".concat(c, "-").concat(s);
			}
			var d = FormatCalendarAnnotation(l, t);
			return d && (s += d), s;
		}
		function TemporalYearMonthToString(e) {
			var t = arguments.length > 1 && void 0 !== arguments[1] ? arguments[1] : "auto", n = GetSlot(e, D), r = n.year, a = n.month, o = n.day, i = ISOYearString(r), u = ISODateTimePartString(a), s = "".concat(i, "-").concat(u), l = GetSlot(e, T);
			if ("always" === t || "critical" === t || "iso8601" !== l) {
				var c = ISODateTimePartString(o);
				s += "-".concat(c);
			}
			var d = FormatCalendarAnnotation(l, t);
			return d && (s += d), s;
		}
		function TemporalZonedDateTimeToString(e, t) {
			var n = arguments.length > 2 && void 0 !== arguments[2] ? arguments[2] : "auto", r = arguments.length > 3 && void 0 !== arguments[3] ? arguments[3] : "auto", a = arguments.length > 4 && void 0 !== arguments[4] ? arguments[4] : "auto", o = arguments.length > 5 && void 0 !== arguments[5] ? arguments[5] : void 0, i = GetSlot(e, v);
			if (o) {
				var u = o.unit;
				i = RoundTemporalInstant(i, o.increment, u, o.roundingMode);
			}
			var s = GetSlot(e, _), l = GetOffsetNanosecondsFor(s, i), c = ISODateTimeToString(GetISODateTimeFor(s, i), "iso8601", t, "never");
			return "never" !== a && (c += FormatDateTimeUTCOffsetRounded(l)), "never" !== r && (c += "[".concat("critical" === r ? "!" : "").concat(s, "]")), c + FormatCalendarAnnotation(GetSlot(e, T), n);
		}
		function IsOffsetTimeZoneIdentifier(e) {
			return He.test(e);
		}
		function ParseDateTimeUTCOffset(e) {
			var t = Xe.exec(e);
			if (!t) throw new RangeError("invalid time zone offset: ".concat(e, "; must match ±HH:MM[:SS.SSSSSSSSS]"));
			return ("-" === t[1] ? -1 : 1) * (1e9 * (60 * (60 * +t[2] + +(t[3] || 0)) + +(t[4] || 0)) + +((t[5] || 0) + "000000000").slice(0, 9));
		}
		var ze = void 0, qe = Object.assign(Object.create(null), {
			"/": !0,
			"-": !0,
			_: !0
		});
		function GetAvailableNamedTimeZoneIdentifier(e) {
			var t, n, r;
			if (void 0 === ze) {
				var a, o, i = null === (a = (o = Intl).supportedValuesOf) || void 0 === a ? void 0 : a.call(o, "timeZone");
				if (i) {
					ze = /* @__PURE__ */ new Map();
					for (var u = 0; u < i.length; u++) {
						var s = i[u];
						ze.set(ASCIILowercase(s), s);
					}
				} else ze = null;
			}
			var l = ASCIILowercase(e), c = null === (t = ze) || void 0 === t ? void 0 : t.get(l);
			if (c) return {
				identifier: c,
				primaryIdentifier: c
			};
			try {
				c = getIntlDateTimeFormatEnUsForTimeZone(e).resolvedOptions().timeZone;
			} catch (e) {
				return;
			}
			if ("antarctica/south_pole" === l && (c = "Antarctica/McMurdo"), Re.has(e)) throw new RangeError("".concat(e, " is a legacy time zone identifier from ICU. Use ").concat(c, " instead"));
			var d = _toConsumableArray(l).map((function(e, t) {
				return 0 === t || qe[l[t - 1]] ? e.toUpperCase() : e;
			})).join("").split("/");
			if (1 === d.length) return "gb-eire" === l ? {
				identifier: "GB-Eire",
				primaryIdentifier: c
			} : {
				identifier: l.length <= 3 || /[-0-9]/.test(l) ? l.toUpperCase() : d[0],
				primaryIdentifier: c
			};
			if ("Etc" === d[0]) {
				var m = [
					"Zulu",
					"Greenwich",
					"Universal"
				].includes(d[1]) ? d[1] : d[1].toUpperCase();
				return {
					identifier: "Etc/".concat(m),
					primaryIdentifier: c
				};
			}
			if ("Us" === d[0]) return {
				identifier: "US/".concat(d[1]),
				primaryIdentifier: c
			};
			var h = /* @__PURE__ */ new Map([
				["Act", "ACT"],
				["Lhi", "LHI"],
				["Nsw", "NSW"],
				["Dar_Es_Salaam", "Dar_es_Salaam"],
				["Port_Of_Spain", "Port_of_Spain"],
				["Port-Au-Prince", "Port-au-Prince"],
				["Isle_Of_Man", "Isle_of_Man"],
				["Comodrivadavia", "ComodRivadavia"],
				["Knox_In", "Knox_IN"],
				["Dumontdurville", "DumontDUrville"],
				["Mcmurdo", "McMurdo"],
				["Denoronha", "DeNoronha"],
				["Easterisland", "EasterIsland"],
				["Bajanorte", "BajaNorte"],
				["Bajasur", "BajaSur"]
			]);
			return d[1] = null !== (n = h.get(d[1])) && void 0 !== n ? n : d[1], d.length > 2 && (d[2] = null !== (r = h.get(d[2])) && void 0 !== r ? r : d[2]), {
				identifier: d.join("/"),
				primaryIdentifier: c
			};
		}
		function GetNamedTimeZoneOffsetNanosecondsImpl(e, t) {
			var n = GetFormatterParts(e, t), r = t % 1e3;
			return r < 0 && (r += 1e3), 1e6 * (GetUTCEpochMilliseconds({
				isoDate: {
					year: n.year,
					month: n.month,
					day: n.day
				},
				time: {
					hour: n.hour,
					minute: n.minute,
					second: n.second,
					millisecond: r
				}
			}) - t);
		}
		function GetNamedTimeZoneOffsetNanoseconds(e, t) {
			return GetNamedTimeZoneOffsetNanosecondsImpl(e, epochNsToMs(t, "floor"));
		}
		function FormatOffsetTimeZoneIdentifier(e) {
			var t = e < 0 ? "-" : "+", n = Math.abs(e), r = FormatTimeString(Math.floor(n / 60), n % 60, 0, 0, "minute");
			return "".concat(t).concat(r);
		}
		function FormatDateTimeUTCOffsetRounded(e) {
			return FormatOffsetTimeZoneIdentifier(RoundNumberToIncrement(e, Se, "halfExpand") / 6e10);
		}
		function GetUTCEpochMilliseconds(e) {
			var t = e.isoDate, n = t.year, r = t.month, a = t.day, o = e.time, i = o.hour, u = o.minute, s = o.second, l = o.millisecond, c = n % 400, d = (n - c) / 400, m = /* @__PURE__ */ new Date();
			return m.setUTCHours(i, u, s, l), m.setUTCFullYear(c, r - 1, a), m.getTime() + we * d;
		}
		function GetUTCEpochNanoseconds(e) {
			var n = GetUTCEpochMilliseconds(e), r = 1e3 * e.time.microsecond + e.time.nanosecond;
			return t.add(epochMsToNs(n), t.BigInt(r));
		}
		function GetISOPartsFromEpoch(e) {
			var n = epochNsToMs(e, "trunc"), r = t.toNumber(t.remainder(e, d));
			r < 0 && (r += 1e6, n -= 1);
			var a = Math.floor(r / 1e3) % 1e3, o = r % 1e3, i = new Date(n);
			return {
				epochMilliseconds: n,
				isoDate: {
					year: i.getUTCFullYear(),
					month: i.getUTCMonth() + 1,
					day: i.getUTCDate()
				},
				time: {
					hour: i.getUTCHours(),
					minute: i.getUTCMinutes(),
					second: i.getUTCSeconds(),
					millisecond: i.getUTCMilliseconds(),
					microsecond: a,
					nanosecond: o
				}
			};
		}
		function GetNamedTimeZoneNextTransition(e, t) {
			if ("UTC" === e) return null;
			var n = epochNsToMs(t, "floor");
			if (n < Ee) return GetNamedTimeZoneNextTransition(e, epochMsToNs(Ee));
			for (var a = Math.max(n, Date.now()) + 366 * ye * 3, o = n, i = GetNamedTimeZoneOffsetNanosecondsImpl(e, o), u = o, s = i; i === s && o < a;) {
				if ((u = o + 2 * ye * 7) > Ie) return null;
				i === (s = GetNamedTimeZoneOffsetNanosecondsImpl(e, u)) && (o = u);
			}
			return i === s ? null : epochMsToNs(bisect((function(t) {
				return GetNamedTimeZoneOffsetNanosecondsImpl(e, t);
			}), o, u, i, s));
		}
		function GetNamedTimeZonePreviousTransition(e, n) {
			if ("UTC" === e) return null;
			var r = epochNsToMs(n, "ceil"), a = Date.now(), o = a + 366 * ye * 3;
			if (r > o) {
				var i = GetNamedTimeZonePreviousTransition(e, epochMsToNs(o));
				if (null === i || t.lessThan(i, epochMsToNs(a))) return i;
			}
			if ("Africa/Casablanca" === e || "Africa/El_Aaiun" === e) {
				var u = Date.UTC(2088, 0, 1);
				if (u < r) return GetNamedTimeZonePreviousTransition(e, epochMsToNs(u));
			}
			var s = r - 1;
			if (s < Ee) return null;
			for (var l = GetNamedTimeZoneOffsetNanosecondsImpl(e, s), c = s, d = l; l === d && s > Ee;) {
				if ((c = s - 2 * ye * 7) < Ee) return null;
				l === (d = GetNamedTimeZoneOffsetNanosecondsImpl(e, c)) && (s = c);
			}
			return l === d ? null : epochMsToNs(bisect((function(t) {
				return GetNamedTimeZoneOffsetNanosecondsImpl(e, t);
			}), c, s, d, l));
		}
		function GetFormatterParts(e, t) {
			return function parseFromEnUsFormat(e) {
				var t = e.split(/[^\w]+/);
				if (7 !== t.length) throw new RangeError("expected 7 parts in \"".concat(e));
				var n = +t[0], r = +t[1], a = +t[2], o = t[3];
				if ("b" === o[0] || "B" === o[0]) a = 1 - a;
				else if ("a" !== o[0] && "A" !== o[0]) throw new RangeError("Unknown era ".concat(o, " in \"").concat(e));
				var i = "24" === t[4] ? 0 : +t[4], u = +t[5], s = +t[6];
				if (!(Number.isFinite(a) && Number.isFinite(n) && Number.isFinite(r) && Number.isFinite(i) && Number.isFinite(u) && Number.isFinite(s))) throw new RangeError("Invalid number in \"".concat(e));
				return {
					year: a,
					month: n,
					day: r,
					hour: i,
					minute: u,
					second: s
				};
			}(getIntlDateTimeFormatEnUsForTimeZone(e).format(t));
		}
		function LeapYear(e) {
			return !(void 0 === e || e % 4 != 0 || e % 100 == 0 && e % 400 != 0);
		}
		function ISODaysInMonth(e, t) {
			return {
				standard: [
					31,
					28,
					31,
					30,
					31,
					30,
					31,
					31,
					30,
					31,
					30,
					31
				],
				leapyear: [
					31,
					29,
					31,
					30,
					31,
					30,
					31,
					31,
					30,
					31,
					30,
					31
				]
			}[LeapYear(e) ? "leapyear" : "standard"][t - 1];
		}
		function DurationSign(e) {
			for (var t = [
				GetSlot(e, O),
				GetSlot(e, b),
				GetSlot(e, w),
				GetSlot(e, k),
				GetSlot(e, E),
				GetSlot(e, B),
				GetSlot(e, R),
				GetSlot(e, G),
				GetSlot(e, M),
				GetSlot(e, A)
			], n = 0; n < t.length; n++) {
				var r = t[n];
				if (0 !== r) return r < 0 ? -1 : 1;
			}
			return 0;
		}
		function DateDurationSign(e) {
			for (var t = [
				"years",
				"months",
				"weeks",
				"days"
			], n = 0; n < t.length; n++) {
				var r = e[t[n]];
				if (0 !== r) return r < 0 ? -1 : 1;
			}
			return 0;
		}
		function InternalDurationSign(e) {
			var t = DateDurationSign(e.date);
			return 0 !== t ? t : e.time.sign();
		}
		function BalanceISOYearMonth(e, t) {
			var n = e, r = t;
			if (!Number.isFinite(n) || !Number.isFinite(r)) throw new RangeError("infinity is out of range");
			return r -= 1, n += Math.floor(r / 12), (r %= 12) < 0 && (r += 12), {
				year: n,
				month: r += 1
			};
		}
		function BalanceISODate(e, t, n) {
			var r = e, a = t, o = n;
			if (!Number.isFinite(o)) throw new RangeError("infinity is out of range");
			var i = BalanceISOYearMonth(r, a);
			r = i.year, a = i.month;
			var u = 146097;
			if (Math.abs(o) > u) {
				var s = Math.trunc(o / u);
				r += 400 * s, o -= s * u;
			}
			for (var l = 0, c = a > 2 ? r : r - 1; o < -(l = LeapYear(c) ? 366 : 365);) r -= 1, c -= 1, o += l;
			for (c += 1; o > (l = LeapYear(c) ? 366 : 365);) r += 1, c += 1, o -= l;
			for (; o < 1;) {
				var d = BalanceISOYearMonth(r, a - 1);
				o += ISODaysInMonth(r = d.year, a = d.month);
			}
			for (; o > ISODaysInMonth(r, a);) {
				o -= ISODaysInMonth(r, a);
				var m = BalanceISOYearMonth(r, a + 1);
				r = m.year, a = m.month;
			}
			return {
				year: r,
				month: a,
				day: o
			};
		}
		function BalanceISODateTime(e, t, n, r, a, o, i, u, s) {
			var l = BalanceTime(r, a, o, i, u, s);
			return CombineISODateAndTimeRecord(BalanceISODate(e, t, n + l.deltaDays), l);
		}
		function BalanceTime(e, t, n, r, a, o) {
			var i = e, u = t, s = n, l = r, c = a, d = o, m = TruncatingDivModByPowerOf10(d, 3);
			c += m.div, (d = m.mod) < 0 && (c -= 1, d += 1e3);
			var h = TruncatingDivModByPowerOf10(c, 3);
			l += h.div, (c = h.mod) < 0 && (l -= 1, c += 1e3), s += Math.trunc(l / 1e3), (l %= 1e3) < 0 && (s -= 1, l += 1e3), u += Math.trunc(s / 60), (s %= 60) < 0 && (u -= 1, s += 60), i += Math.trunc(u / 60), (u %= 60) < 0 && (i -= 1, u += 60);
			var f = Math.trunc(i / 24);
			return (i %= 24) < 0 && (f -= 1, i += 24), {
				deltaDays: f += 0,
				hour: i += 0,
				minute: u += 0,
				second: s += 0,
				millisecond: l += 0,
				microsecond: c += 0,
				nanosecond: d += 0
			};
		}
		function DateDurationDays(e, t) {
			var n = AdjustDateDurationRecord(e, 0);
			if (0 === DateDurationSign(n)) return e.days;
			var r = GetSlot(t, D), a = CalendarDateAdd(GetSlot(t, T), r, n, "constrain"), o = ISODateToEpochDays(r.year, r.month - 1, r.day), i = ISODateToEpochDays(a.year, a.month - 1, a.day) - o;
			return e.days + i;
		}
		function CreateNegatedTemporalDuration(e) {
			return new (GetIntrinsic("%Temporal.Duration%"))(-GetSlot(e, O), -GetSlot(e, b), -GetSlot(e, w), -GetSlot(e, k), -GetSlot(e, E), -GetSlot(e, B), -GetSlot(e, R), -GetSlot(e, G), -GetSlot(e, M), -GetSlot(e, A));
		}
		function ConstrainToRange(e, t, n) {
			return Math.min(n, Math.max(t, e));
		}
		function ConstrainISODate(e, t, n) {
			var r = ConstrainToRange(t, 1, 12);
			return {
				year: e,
				month: r,
				day: ConstrainToRange(n, 1, ISODaysInMonth(e, r))
			};
		}
		function RejectToRange(e, t, n) {
			if (e < t || e > n) throw new RangeError("value out of range: ".concat(t, " <= ").concat(e, " <= ").concat(n));
		}
		function RejectISODate(e, t, n) {
			RejectToRange(t, 1, 12), RejectToRange(n, 1, ISODaysInMonth(e, t));
		}
		function RejectDateRange(e) {
			RejectDateTimeRange(CombineISODateAndTimeRecord(e, {
				deltaDays: 0,
				hour: 12,
				minute: 0,
				second: 0,
				millisecond: 0,
				microsecond: 0,
				nanosecond: 0
			}));
		}
		function RejectTime(e, t, n, r, a, o) {
			RejectToRange(e, 0, 23), RejectToRange(t, 0, 59), RejectToRange(n, 0, 59), RejectToRange(r, 0, 999), RejectToRange(a, 0, 999), RejectToRange(o, 0, 999);
		}
		function RejectDateTime(e, t, n, r, a, o, i, u, s) {
			RejectISODate(e, t, n), RejectTime(r, a, o, i, u, s);
		}
		function RejectDateTimeRange(e) {
			var n = GetUTCEpochNanoseconds(e);
			(t.lessThan(n, Oe) || t.greaterThan(n, be)) && ValidateEpochNanoseconds(n);
		}
		function AssertISODateTimeWithinLimits(e) {
			GetUTCEpochNanoseconds(e);
		}
		function ValidateEpochNanoseconds(e) {
			if (t.lessThan(e, _e) || t.greaterThan(e, Ce)) throw new RangeError("date/time value is outside of supported range");
		}
		function RejectYearMonthRange(e) {
			var t = e.year, n = e.month;
			RejectToRange(t, Fe, ke), t === Fe ? RejectToRange(n, 4, 12) : t === ke && RejectToRange(n, 1, 9);
		}
		function RejectDuration(e, t, n, r, a, o, i, u, s, l) {
			for (var c = 0, d = [
				e,
				t,
				n,
				r,
				a,
				o,
				i,
				u,
				s,
				l
			], m = 0; m < d.length; m++) {
				var h = d[m];
				if (h === 1 / 0 || h === -1 / 0) throw new RangeError("infinite values not allowed as duration fields");
				if (0 !== h) {
					var f = h < 0 ? -1 : 1;
					if (0 !== c && f !== c) throw new RangeError("mixed-sign values not allowed as duration fields");
					c = f;
				}
			}
			if (Math.abs(e) >= Math.pow(2, 32) || Math.abs(t) >= Math.pow(2, 32) || Math.abs(n) >= Math.pow(2, 32)) throw new RangeError("years, months, and weeks must be < 2³²");
			var p = TruncatingDivModByPowerOf10(u, 3), v = TruncatingDivModByPowerOf10(s, 6), D = TruncatingDivModByPowerOf10(l, 9), g = TruncatingDivModByPowerOf10(1e6 * p.mod + 1e3 * v.mod + D.mod, 9).div, y = 86400 * r + 3600 * a + 60 * o + i + p.div + v.div + D.div + g;
			if (!Number.isSafeInteger(y)) throw new RangeError("total of duration time units cannot exceed 9007199254740991.999999999 s");
		}
		function ToInternalDurationRecord(e) {
			return {
				date: {
					years: GetSlot(e, O),
					months: GetSlot(e, b),
					weeks: GetSlot(e, w),
					days: GetSlot(e, k)
				},
				time: te.fromComponents(GetSlot(e, E), GetSlot(e, B), GetSlot(e, R), GetSlot(e, G), GetSlot(e, M), GetSlot(e, A))
			};
		}
		function ToInternalDurationRecordWith24HourDays(e) {
			var t = te.fromComponents(GetSlot(e, E), GetSlot(e, B), GetSlot(e, R), GetSlot(e, G), GetSlot(e, M), GetSlot(e, A)).add24HourDays(GetSlot(e, k));
			return {
				date: {
					years: GetSlot(e, O),
					months: GetSlot(e, b),
					weeks: GetSlot(e, w),
					days: 0
				},
				time: t
			};
		}
		function ToDateDurationRecordWithoutTime(e) {
			var t = ToInternalDurationRecordWith24HourDays(e), n = Math.trunc(t.time.sec / 86400);
			return RejectDuration(t.date.years, t.date.months, t.date.weeks, n, 0, 0, 0, 0, 0, 0), _objectSpread2(_objectSpread2({}, t.date), {}, { days: n });
		}
		function TemporalDurationFromInternal(e, t) {
			var n = e.time.sign(), r = e.time.abs().subsec, a = 0, o = 0, i = e.time.abs().sec, u = 0, s = 0, l = 0;
			switch (t) {
				case "year":
				case "month":
				case "week":
				case "day":
					a = Math.trunc(r / 1e3), r %= 1e3, o = Math.trunc(a / 1e3), a %= 1e3, i += Math.trunc(o / 1e3), o %= 1e3, u = Math.trunc(i / 60), i %= 60, s = Math.trunc(u / 60), u %= 60, l = Math.trunc(s / 24), s %= 24;
					break;
				case "hour":
					a = Math.trunc(r / 1e3), r %= 1e3, o = Math.trunc(a / 1e3), a %= 1e3, i += Math.trunc(o / 1e3), o %= 1e3, u = Math.trunc(i / 60), i %= 60, s = Math.trunc(u / 60), u %= 60;
					break;
				case "minute":
					a = Math.trunc(r / 1e3), r %= 1e3, o = Math.trunc(a / 1e3), a %= 1e3, i += Math.trunc(o / 1e3), o %= 1e3, u = Math.trunc(i / 60), i %= 60;
					break;
				case "second":
					a = Math.trunc(r / 1e3), r %= 1e3, o = Math.trunc(a / 1e3), a %= 1e3, i += Math.trunc(o / 1e3), o %= 1e3;
					break;
				case "millisecond":
					a = Math.trunc(r / 1e3), r %= 1e3, o = FMAPowerOf10(i, 3, Math.trunc(a / 1e3)), a %= 1e3, i = 0;
					break;
				case "microsecond":
					a = FMAPowerOf10(i, 6, Math.trunc(r / 1e3)), r %= 1e3, i = 0;
					break;
				case "nanosecond": r = FMAPowerOf10(i, 9, r), i = 0;
			}
			return new (GetIntrinsic("%Temporal.Duration%"))(e.date.years, e.date.months, e.date.weeks, e.date.days + n * l, n * s, n * u, n * i, n * o, n * a, n * r);
		}
		function CombineDateAndTimeDuration(e, t) {
			return DateDurationSign(e), t.sign(), {
				date: e,
				time: t
			};
		}
		function ISODateToEpochDays(e, t, n) {
			return GetUTCEpochMilliseconds({
				isoDate: {
					year: e,
					month: t + 1,
					day: n
				},
				time: {
					hour: 0,
					minute: 0,
					second: 0,
					millisecond: 0
				}
			}) / ye;
		}
		function CheckISODaysRange(e) {
			var t = e.year, n = e.month, r = e.day;
			if (Math.abs(ISODateToEpochDays(t, n - 1, r)) > 1e8) throw new RangeError("date/time value is outside the supported range");
		}
		function DifferenceTime(e, t) {
			var n = t.hour - e.hour, r = t.minute - e.minute, a = t.second - e.second, o = t.millisecond - e.millisecond, i = t.microsecond - e.microsecond, u = t.nanosecond - e.nanosecond;
			return te.fromComponents(n, r, a, o, i, u);
		}
		function DifferenceInstant(e, t, n, r, a) {
			var o = te.fromEpochNsDiff(t, e);
			return CombineDateAndTimeDuration({
				years: 0,
				months: 0,
				weeks: 0,
				days: 0
			}, o = RoundTimeDuration(o, n, r, a));
		}
		function DifferenceISODateTime(e, t, n, r) {
			AssertISODateTimeWithinLimits(e), AssertISODateTimeWithinLimits(t);
			var a = DifferenceTime(e.time, t.time), o = a.sign(), i = CompareISODate(e.isoDate, t.isoDate), u = t.isoDate;
			i === o && (u = BalanceISODate(u.year, u.month, u.day + o), a = a.add24HourDays(-o));
			var s = LargerOfTwoTemporalUnits("day", r), l = CalendarDateUntil(n, e.isoDate, u, s);
			return r !== s && (a = a.add24HourDays(l.days), l.days = 0), CombineDateAndTimeDuration(l, a);
		}
		function DifferenceZonedDateTime(e, n, r, o, i) {
			var u = t.subtract(n, e);
			if (t.equal(u, a)) return {
				date: {
					years: 0,
					months: 0,
					weeks: 0,
					days: 0
				},
				time: te.ZERO
			};
			var s, l = t.lessThan(u, a) ? -1 : 1, c = GetISODateTimeFor(r, e), d = GetISODateTimeFor(r, n), m = 0, h = 1 === l ? 2 : 1, f = DifferenceTime(c.time, d.time);
			for (f.sign() === -l && m++; m <= h; m++) {
				var p = GetEpochNanosecondsFor(r, s = CombineISODateAndTimeRecord(BalanceISODate(d.isoDate.year, d.isoDate.month, d.isoDate.day - m * l), c.time), "compatible");
				if ((f = te.fromEpochNsDiff(n, p)).sign() !== -l) break;
			}
			var v = LargerOfTwoTemporalUnits("day", i);
			return CombineDateAndTimeDuration(CalendarDateUntil(o, c.isoDate, s.isoDate, v), f);
		}
		function NudgeToCalendarUnit(e, n, r, a, o, i, u, s, l) {
			var c, d, m, h, f = n;
			switch (s) {
				case "year":
					var p = RoundNumberToIncrement(f.date.years, u, "trunc");
					d = p + u * e, h = _objectSpread2(_objectSpread2({}, m = {
						years: c = p,
						months: 0,
						weeks: 0,
						days: 0
					}), {}, { years: d });
					break;
				case "month":
					var v = RoundNumberToIncrement(f.date.months, u, "trunc");
					c = v, d = v + u * e, m = AdjustDateDurationRecord(f.date, 0, 0, c), h = AdjustDateDurationRecord(f.date, 0, 0, d);
					break;
				case "week":
					var D = AdjustDateDurationRecord(f.date, 0, 0), g = CalendarDateAdd(i, a.isoDate, D, "constrain"), y = CalendarDateUntil(i, g, BalanceISODate(g.year, g.month, g.day + f.date.days), "week"), T = RoundNumberToIncrement(f.date.weeks + y.weeks, u, "trunc");
					c = T, d = T + u * e, m = AdjustDateDurationRecord(f.date, 0, c), h = AdjustDateDurationRecord(f.date, 0, d);
					break;
				case "day":
					var S = RoundNumberToIncrement(f.date.days, u, "trunc");
					c = S, d = S + u * e, m = AdjustDateDurationRecord(f.date, c), h = AdjustDateDurationRecord(f.date, d);
			}
			var I, C, _ = CalendarDateAdd(i, a.isoDate, m, "constrain"), O = CalendarDateAdd(i, a.isoDate, h, "constrain"), b = CombineISODateAndTimeRecord(_, a.time), w = CombineISODateAndTimeRecord(O, a.time);
			o ? (I = GetEpochNanosecondsFor(o, b, "compatible"), C = GetEpochNanosecondsFor(o, w, "compatible")) : (I = GetUTCEpochNanoseconds(b), C = GetUTCEpochNanoseconds(w));
			var k = te.fromEpochNsDiff(r, I), E = te.fromEpochNsDiff(C, I), B = GetUnsignedRoundingMode(l, e < 0 ? "negative" : "positive"), R = k.add(k).abs().subtract(E.abs()).sign(), G = Math.abs(c) / u % 2 == 0, M = k.isZero() ? Math.abs(c) : k.cmp(E) ? ApplyUnsignedRoundingMode(Math.abs(c), Math.abs(d), R, G, B) : Math.abs(d), A = new te(t.add(t.multiply(E.totalNs, t.BigInt(c)), t.multiply(k.totalNs, t.BigInt(u * e)))).fdiv(E.totalNs), P = M === Math.abs(d);
			return {
				nudgeResult: {
					duration: f = {
						date: P ? h : m,
						time: te.ZERO
					},
					nudgedEpochNs: P ? C : I,
					didExpandCalendarUnit: P
				},
				total: A
			};
		}
		function RoundRelativeDuration(e, n, r, a, o, i, u, s, l) {
			var c, d = e, m = IsCalendarUnit(s) || a && "day" === s, h = InternalDurationSign(d) < 0 ? -1 : 1;
			return c = m ? NudgeToCalendarUnit(h, d, n, r, a, o, u, s, l).nudgeResult : a ? function NudgeToZonedTime(e, n, r, a, o, i, u, s) {
				var l = n, c = CalendarDateAdd(o, r.isoDate, l.date, "constrain"), d = CombineISODateAndTimeRecord(c, r.time), m = CombineISODateAndTimeRecord(BalanceISODate(c.year, c.month, c.day + e), r.time), h = GetEpochNanosecondsFor(a, d, "compatible"), f = GetEpochNanosecondsFor(a, m, "compatible"), p = te.fromEpochNsDiff(f, h);
				if (p.sign() !== e) throw new RangeError("time zone returned inconsistent Instants");
				var v, D, g = t.BigInt(Je[u] * i), y = l.time.round(g, s), T = y.subtract(p), S = T.sign() !== -e;
				return S ? (v = e, D = (y = T.round(g, s)).addToEpochNs(f)) : (v = 0, D = y.addToEpochNs(h)), {
					duration: CombineDateAndTimeDuration(AdjustDateDurationRecord(l.date, l.date.days + v), y),
					nudgedEpochNs: D,
					didExpandCalendarUnit: S
				};
			}(h, d, r, a, o, u, s, l) : function NudgeToDayOrTime(e, n, r, a, o, i) {
				var u = e, s = u.time.add24HourDays(u.date.days), l = s.round(t.BigInt(a * Je[o]), i), c = l.subtract(s), d = s.divmod(Te).quotient, m = l.divmod(Te).quotient, h = Math.sign(m - d) === s.sign(), f = c.addToEpochNs(n), p = 0, v = l;
				return "date" === TemporalUnitCategory(r) && (p = m, v = l.add(te.fromComponents(24 * -m, 0, 0, 0, 0, 0))), {
					duration: {
						date: AdjustDateDurationRecord(u.date, p),
						time: v
					},
					nudgedEpochNs: f,
					didExpandCalendarUnit: h
				};
			}(d, n, i, u, s, l), d = c.duration, c.didExpandCalendarUnit && "week" !== s && (d = function BubbleRelativeDuration(e, t, n, r, a, o, i, u) {
				var s = t;
				if (u === i) return s;
				for (var l = Ye.indexOf(i), c = Ye.indexOf(u) - 1; c >= l; c--) {
					var d = Ye[c];
					if ("week" !== d || "week" === i) {
						var m = void 0;
						switch (d) {
							case "year":
								m = {
									years: s.date.years + e,
									months: 0,
									weeks: 0,
									days: 0
								};
								break;
							case "month":
								var h = s.date.months + e;
								m = AdjustDateDurationRecord(s.date, 0, 0, h);
								break;
							case "week":
								var f = s.date.weeks + e;
								m = AdjustDateDurationRecord(s.date, 0, f);
						}
						var p = CombineISODateAndTimeRecord(CalendarDateAdd(o, r.isoDate, m, "constrain"), r.time);
						if (compare(n, a ? GetEpochNanosecondsFor(a, p, "compatible") : GetUTCEpochNanoseconds(p)) === -e) break;
						s = {
							date: m,
							time: te.ZERO
						};
					}
				}
				return s;
			}(h, d, c.nudgedEpochNs, r, a, o, i, LargerOfTwoTemporalUnits(s, "day"))), d;
		}
		function TotalRelativeDuration(e, t, n, r, a, o) {
			return IsCalendarUnit(o) || r && "day" === o ? NudgeToCalendarUnit(InternalDurationSign(e) < 0 ? -1 : 1, e, t, n, r, a, 1, o, "trunc").total : TotalTimeDuration(e.time.add24HourDays(e.date.days), o);
		}
		function DifferencePlainDateTimeWithRounding(e, t, n, r, a, o, i) {
			if (0 == CompareISODateTime(e, t)) return {
				date: {
					years: 0,
					months: 0,
					weeks: 0,
					days: 0
				},
				time: te.ZERO
			};
			RejectDateTimeRange(e), RejectDateTimeRange(t);
			var u = DifferenceISODateTime(e, t, n, r);
			return "nanosecond" === o && 1 === a ? u : RoundRelativeDuration(u, GetUTCEpochNanoseconds(t), e, null, n, r, a, o, i);
		}
		function DifferenceZonedDateTimeWithRounding(e, t, n, r, a, o, i, u) {
			if ("time" === TemporalUnitCategory(a)) return DifferenceInstant(e, t, o, i, u);
			var s = DifferenceZonedDateTime(e, t, n, r, a);
			return "nanosecond" === i && 1 === o ? s : RoundRelativeDuration(s, t, GetISODateTimeFor(n, e), n, r, a, o, i, u);
		}
		function GetDifferenceSettings(e, t, n, r, a, o) {
			var i = Pe.reduce((function(e, t) {
				var a = t[0], o = t[1], i = t[2];
				return "datetime" !== n && i !== n || r.includes(o) || e.push(o, a), e;
			}), []), u = GetTemporalUnitValuedOption(t, "largestUnit", n, "auto");
			if (r.includes(u)) throw new RangeError("largestUnit must be one of ".concat(i.join(", "), ", not ").concat(u));
			var s = GetTemporalRoundingIncrementOption(t), l = GetRoundingModeOption(t, "trunc");
			"since" === e && (l = function NegateRoundingMode(e) {
				switch (e) {
					case "ceil": return "floor";
					case "floor": return "ceil";
					case "halfCeil": return "halfFloor";
					case "halfFloor": return "halfCeil";
					default: return e;
				}
			}(l));
			var c = GetTemporalUnitValuedOption(t, "smallestUnit", n, a);
			if (r.includes(c)) throw new RangeError("smallestUnit must be one of ".concat(i.join(", "), ", not ").concat(c));
			var d = LargerOfTwoTemporalUnits(o, c);
			if ("auto" === u && (u = d), LargerOfTwoTemporalUnits(u, c) !== u) throw new RangeError("largestUnit ".concat(u, " cannot be smaller than smallestUnit ").concat(c));
			var m = {
				hour: 24,
				minute: 60,
				second: 60,
				millisecond: 1e3,
				microsecond: 1e3,
				nanosecond: 1e3
			}[c];
			return void 0 !== m && ValidateTemporalRoundingIncrement(s, m, !1), {
				largestUnit: u,
				roundingIncrement: s,
				roundingMode: l,
				smallestUnit: c
			};
		}
		function DifferenceTemporalInstant(e, t, n, r) {
			var a = ToTemporalInstant(n), o = GetDifferenceSettings(e, GetOptionsObject(r), "time", [], "nanosecond", "second"), i = TemporalDurationFromInternal(DifferenceInstant(GetSlot(t, v), GetSlot(a, v), o.roundingIncrement, o.smallestUnit, o.roundingMode), o.largestUnit);
			return "since" === e && (i = CreateNegatedTemporalDuration(i)), i;
		}
		function DifferenceTemporalPlainDate(e, t, n, r) {
			var a = ToTemporalDate(n), o = GetSlot(t, T), i = GetSlot(a, T);
			if (!CalendarEquals(o, i)) throw new RangeError("cannot compute difference between dates of ".concat(o, " and ").concat(i, " calendars"));
			var u = GetDifferenceSettings(e, GetOptionsObject(r), "date", [], "day", "day"), s = GetIntrinsic("%Temporal.Duration%"), l = GetSlot(t, D), c = GetSlot(a, D);
			if (0 === CompareISODate(l, c)) return new s();
			var d = {
				date: CalendarDateUntil(o, l, c, u.largestUnit),
				time: te.ZERO
			};
			if ("day" !== u.smallestUnit || 1 !== u.roundingIncrement) {
				var m = CombineISODateAndTimeRecord(l, {
					deltaDays: 0,
					hour: 0,
					minute: 0,
					second: 0,
					millisecond: 0,
					microsecond: 0,
					nanosecond: 0
				});
				d = RoundRelativeDuration(d, GetUTCEpochNanoseconds(CombineISODateAndTimeRecord(c, {
					deltaDays: 0,
					hour: 0,
					minute: 0,
					second: 0,
					millisecond: 0,
					microsecond: 0,
					nanosecond: 0
				})), m, null, o, u.largestUnit, u.roundingIncrement, u.smallestUnit, u.roundingMode);
			}
			var h = TemporalDurationFromInternal(d, "day");
			return "since" === e && (h = CreateNegatedTemporalDuration(h)), h;
		}
		function DifferenceTemporalPlainDateTime(e, t, n, r) {
			var a = ToTemporalDateTime(n), o = GetSlot(t, T), i = GetSlot(a, T);
			if (!CalendarEquals(o, i)) throw new RangeError("cannot compute difference between dates of ".concat(o, " and ").concat(i, " calendars"));
			var u = GetDifferenceSettings(e, GetOptionsObject(r), "datetime", [], "nanosecond", "day"), s = GetIntrinsic("%Temporal.Duration%"), l = GetSlot(t, g), c = GetSlot(a, g);
			if (0 === CompareISODateTime(l, c)) return new s();
			var d = TemporalDurationFromInternal(DifferencePlainDateTimeWithRounding(l, c, o, u.largestUnit, u.roundingIncrement, u.smallestUnit, u.roundingMode), u.largestUnit);
			return "since" === e && (d = CreateNegatedTemporalDuration(d)), d;
		}
		function DifferenceTemporalPlainTime(e, t, n, r) {
			var a = ToTemporalTime(n), o = GetDifferenceSettings(e, GetOptionsObject(r), "time", [], "nanosecond", "hour"), i = DifferenceTime(GetSlot(t, y), GetSlot(a, y)), u = TemporalDurationFromInternal(CombineDateAndTimeDuration({
				years: 0,
				months: 0,
				weeks: 0,
				days: 0
			}, i = RoundTimeDuration(i, o.roundingIncrement, o.smallestUnit, o.roundingMode)), o.largestUnit);
			return "since" === e && (u = CreateNegatedTemporalDuration(u)), u;
		}
		function DifferenceTemporalPlainYearMonth(e, t, n, r) {
			var a = ToTemporalYearMonth(n), o = GetSlot(t, T), i = GetSlot(a, T);
			if (!CalendarEquals(o, i)) throw new RangeError("cannot compute difference between months of ".concat(o, " and ").concat(i, " calendars"));
			var u = GetDifferenceSettings(e, GetOptionsObject(r), "date", ["week", "day"], "month", "year"), s = GetIntrinsic("%Temporal.Duration%");
			if (0 == CompareISODate(GetSlot(t, D), GetSlot(a, D))) return new s();
			var l = ISODateToFields(o, GetSlot(t, D), "year-month");
			l.day = 1;
			var c = CalendarDateFromFields(o, l, "constrain"), d = ISODateToFields(o, GetSlot(a, D), "year-month");
			d.day = 1;
			var m = CalendarDateFromFields(o, d, "constrain"), h = {
				date: AdjustDateDurationRecord(CalendarDateUntil(o, c, m, u.largestUnit), 0, 0),
				time: te.ZERO
			};
			if ("month" !== u.smallestUnit || 1 !== u.roundingIncrement) {
				var f = CombineISODateAndTimeRecord(c, {
					deltaDays: 0,
					hour: 0,
					minute: 0,
					second: 0,
					millisecond: 0,
					microsecond: 0,
					nanosecond: 0
				});
				h = RoundRelativeDuration(h, GetUTCEpochNanoseconds(CombineISODateAndTimeRecord(m, {
					deltaDays: 0,
					hour: 0,
					minute: 0,
					second: 0,
					millisecond: 0,
					microsecond: 0,
					nanosecond: 0
				})), f, null, o, u.largestUnit, u.roundingIncrement, u.smallestUnit, u.roundingMode);
			}
			var p = TemporalDurationFromInternal(h, "day");
			return "since" === e && (p = CreateNegatedTemporalDuration(p)), p;
		}
		function DifferenceTemporalZonedDateTime(e, n, r, a) {
			var o = ToTemporalZonedDateTime(r), i = GetSlot(n, T), u = GetSlot(o, T);
			if (!CalendarEquals(i, u)) throw new RangeError("cannot compute difference between dates of ".concat(i, " and ").concat(u, " calendars"));
			var s, l = GetDifferenceSettings(e, GetOptionsObject(a), "datetime", [], "nanosecond", "hour"), c = GetSlot(n, v), d = GetSlot(o, v), m = GetIntrinsic("%Temporal.Duration%");
			if ("date" !== TemporalUnitCategory(l.largestUnit)) s = TemporalDurationFromInternal(DifferenceInstant(c, d, l.roundingIncrement, l.smallestUnit, l.roundingMode), l.largestUnit);
			else {
				var h = GetSlot(n, _);
				if (!TimeZoneEquals(h, GetSlot(o, _))) throw new RangeError("When calculating difference between time zones, largestUnit must be 'hours' or smaller because day lengths can vary between time zones due to DST or time zone offset changes.");
				if (t.equal(c, d)) return new m();
				s = TemporalDurationFromInternal(DifferenceZonedDateTimeWithRounding(c, d, h, i, l.largestUnit, l.roundingIncrement, l.smallestUnit, l.roundingMode), "hour");
			}
			return "since" === e && (s = CreateNegatedTemporalDuration(s)), s;
		}
		function AddTime(e, t) {
			var n = e.hour, r = e.minute, a = e.second, o = e.millisecond, i = e.microsecond, u = a, s = e.nanosecond;
			return BalanceTime(n, r, u += t.sec, o, i, s += t.subsec);
		}
		function AddInstant(e, t) {
			var n = t.addToEpochNs(e);
			return ValidateEpochNanoseconds(n), n;
		}
		function AddZonedDateTime(e, t, n, r) {
			var a = arguments.length > 4 && void 0 !== arguments[4] ? arguments[4] : "constrain";
			if (0 === DateDurationSign(r.date)) return AddInstant(e, r.time);
			var o = GetISODateTimeFor(t, e);
			return AddInstant(GetEpochNanosecondsFor(t, CombineISODateAndTimeRecord(CalendarDateAdd(n, o.isoDate, r.date, a), o.time), "compatible"), r.time);
		}
		function AddDurations(e, t, n) {
			var r = ToTemporalDuration(n);
			"subtract" === e && (r = CreateNegatedTemporalDuration(r));
			var a = LargerOfTwoTemporalUnits(DefaultTemporalLargestUnit(t), DefaultTemporalLargestUnit(r));
			if (IsCalendarUnit(a)) throw new RangeError("For years, months, or weeks arithmetic, use date arithmetic relative to a starting point");
			var o = ToInternalDurationRecordWith24HourDays(t), i = ToInternalDurationRecordWith24HourDays(r);
			return TemporalDurationFromInternal(CombineDateAndTimeDuration({
				years: 0,
				months: 0,
				weeks: 0,
				days: 0
			}, o.time.add(i.time)), a);
		}
		function AddDurationToInstant(e, t, n) {
			var r = ToTemporalDuration(n);
			"subtract" === e && (r = CreateNegatedTemporalDuration(r));
			var a = DefaultTemporalLargestUnit(r);
			if ("date" === TemporalUnitCategory(a)) throw new RangeError("Duration field ".concat(a, " not supported by Temporal.Instant. Try Temporal.ZonedDateTime instead."));
			var o = ToInternalDurationRecordWith24HourDays(r);
			return CreateTemporalInstant(AddInstant(GetSlot(t, v), o.time));
		}
		function AddDurationToDate(e, t, n, r) {
			var a = GetSlot(t, T), o = ToTemporalDuration(n);
			"subtract" === e && (o = CreateNegatedTemporalDuration(o));
			var i = ToDateDurationRecordWithoutTime(o), u = GetTemporalOverflowOption(GetOptionsObject(r));
			return CreateTemporalDate(CalendarDateAdd(a, GetSlot(t, D), i, u), a);
		}
		function AddDurationToDateTime(e, t, n, r) {
			var a = ToTemporalDuration(n);
			"subtract" === e && (a = CreateNegatedTemporalDuration(a));
			var o = GetTemporalOverflowOption(GetOptionsObject(r)), i = GetSlot(t, T), u = ToInternalDurationRecordWith24HourDays(a), s = GetSlot(t, g), l = AddTime(s.time, u.time), c = AdjustDateDurationRecord(u.date, l.deltaDays);
			return RejectDuration(c.years, c.months, c.weeks, c.days, 0, 0, 0, 0, 0, 0), CreateTemporalDateTime(CombineISODateAndTimeRecord(CalendarDateAdd(i, s.isoDate, c, o), l), i);
		}
		function AddDurationToTime(e, t, n) {
			var r = ToTemporalDuration(n);
			"subtract" === e && (r = CreateNegatedTemporalDuration(r));
			var a = ToInternalDurationRecordWith24HourDays(r), o = AddTime(GetSlot(t, y), a.time);
			return CreateTemporalTime(RegulateTime(o.hour, o.minute, o.second, o.millisecond, o.microsecond, o.nanosecond, "reject"));
		}
		function AddDurationToYearMonth(e, t, n, r) {
			var a = ToTemporalDuration(n);
			"subtract" === e && (a = CreateNegatedTemporalDuration(a));
			var o = GetTemporalOverflowOption(GetOptionsObject(r)), i = DurationSign(a), u = GetSlot(t, T), s = ISODateToFields(u, GetSlot(t, D), "year-month");
			s.day = 1;
			var l = CalendarDateFromFields(u, s, "constrain");
			if (i < 0) {
				var c = CalendarDateAdd(u, l, { months: 1 }, "constrain");
				l = BalanceISODate(c.year, c.month, c.day - 1);
			}
			var d = ToDateDurationRecordWithoutTime(a);
			return RejectDateRange(l), CreateTemporalYearMonth(CalendarYearMonthFromFields(u, ISODateToFields(u, CalendarDateAdd(u, l, d, o), "year-month"), o), u);
		}
		function AddDurationToZonedDateTime(e, t, n, r) {
			var a = ToTemporalDuration(n);
			"subtract" === e && (a = CreateNegatedTemporalDuration(a));
			var o = GetTemporalOverflowOption(GetOptionsObject(r)), i = GetSlot(t, _), u = GetSlot(t, T), s = ToInternalDurationRecord(a);
			return CreateTemporalZonedDateTime(AddZonedDateTime(GetSlot(t, v), i, u, s, o), i, u);
		}
		function RoundNumberToIncrement(e, t, n) {
			var r = Math.trunc(e / t), a = e % t, o = e < 0 ? "negative" : "positive", i = Math.abs(r), u = i + 1, s = ComparisonResult(Math.abs(2 * a) - t), l = i % 2 == 0, c = GetUnsignedRoundingMode(n, o), d = 0 === a ? i : ApplyUnsignedRoundingMode(i, u, s, l, c);
			return t * ("positive" === o ? d : -d);
		}
		function RoundTemporalInstant(e, n, r, u) {
			var s = Je[r] * n;
			return function RoundNumberToIncrementAsIfPositive(e, n, r) {
				var u, s, l = ensureJSBI(e), c = ensureJSBI(n), d = t.divide(l, c), m = t.remainder(l, c), h = GetUnsignedRoundingMode(r, "positive");
				t.lessThan(l, a) ? (u = t.subtract(d, o), s = d) : (u = d, s = t.add(d, o));
				var f = compare(abs(t.multiply(m, i)), c) * (t.lessThan(l, a) ? -1 : 1) + 0, p = t.equal(m, a) ? d : ApplyUnsignedRoundingMode(u, s, f, isEven(u), h);
				return t.multiply(p, c);
			}(e, t.BigInt(s), u);
		}
		function RoundISODateTime(e, t, n, r) {
			AssertISODateTimeWithinLimits(e);
			var a = e.isoDate, o = a.year, i = a.month, u = a.day, s = RoundTime(e.time, t, n, r);
			return CombineISODateAndTimeRecord(BalanceISODate(o, i, u + s.deltaDays), s);
		}
		function RoundTime(e, t, n, r) {
			var a, o = e.hour, i = e.minute, u = e.second, s = e.millisecond, l = e.microsecond, c = e.nanosecond;
			switch (n) {
				case "day":
				case "hour":
					a = 1e3 * (1e3 * (1e3 * (60 * (60 * o + i) + u) + s) + l) + c;
					break;
				case "minute":
					a = 1e3 * (1e3 * (1e3 * (60 * i + u) + s) + l) + c;
					break;
				case "second":
					a = 1e3 * (1e3 * (1e3 * u + s) + l) + c;
					break;
				case "millisecond":
					a = 1e3 * (1e3 * s + l) + c;
					break;
				case "microsecond":
					a = 1e3 * l + c;
					break;
				case "nanosecond": a = c;
			}
			var d = Je[n], m = RoundNumberToIncrement(a, d * t, r) / d;
			switch (n) {
				case "day": return {
					deltaDays: m,
					hour: 0,
					minute: 0,
					second: 0,
					millisecond: 0,
					microsecond: 0,
					nanosecond: 0
				};
				case "hour": return BalanceTime(m, 0, 0, 0, 0, 0);
				case "minute": return BalanceTime(o, m, 0, 0, 0, 0);
				case "second": return BalanceTime(o, i, m, 0, 0, 0);
				case "millisecond": return BalanceTime(o, i, u, m, 0, 0);
				case "microsecond": return BalanceTime(o, i, u, s, m, 0);
				case "nanosecond": return BalanceTime(o, i, u, s, l, m);
				default: throw new Error("Invalid unit ".concat(n));
			}
		}
		function RoundTimeDuration(e, n, r, a) {
			var o = Je[r];
			return e.round(t.BigInt(o * n), a);
		}
		function TotalTimeDuration(e, n) {
			var r = Je[n];
			return e.fdiv(t.BigInt(r));
		}
		function CompareISODate(e, t) {
			return e.year !== t.year ? ComparisonResult(e.year - t.year) : e.month !== t.month ? ComparisonResult(e.month - t.month) : e.day !== t.day ? ComparisonResult(e.day - t.day) : 0;
		}
		function CompareTimeRecord(e, t) {
			return e.hour !== t.hour ? ComparisonResult(e.hour - t.hour) : e.minute !== t.minute ? ComparisonResult(e.minute - t.minute) : e.second !== t.second ? ComparisonResult(e.second - t.second) : e.millisecond !== t.millisecond ? ComparisonResult(e.millisecond - t.millisecond) : e.microsecond !== t.microsecond ? ComparisonResult(e.microsecond - t.microsecond) : e.nanosecond !== t.nanosecond ? ComparisonResult(e.nanosecond - t.nanosecond) : 0;
		}
		function CompareISODateTime(e, t) {
			var n = CompareISODate(e.isoDate, t.isoDate);
			return 0 !== n ? n : CompareTimeRecord(e.time, t.time);
		}
		function ToBigIntExternal(e) {
			var t = ToBigInt(e);
			return void 0 !== globalThis.BigInt ? globalThis.BigInt(t.toString(10)) : t;
		}
		function epochNsToMs(e, n) {
			var r = divmod(ensureJSBI(e), d), a = r.quotient, o = r.remainder, i = t.toNumber(a);
			return "floor" === n && t.toNumber(o) < 0 && (i -= 1), "ceil" === n && t.toNumber(o) > 0 && (i += 1), i;
		}
		function epochMsToNs(e) {
			if (!Number.isInteger(e)) throw new RangeError("epoch milliseconds must be an integer");
			return t.multiply(t.BigInt(e), d);
		}
		function ToBigInt(e) {
			var n = e;
			if ("object" === _typeof(e)) {
				var r = e[Symbol.toPrimitive];
				r && "function" == typeof r && (n = r.call(e, "number"));
			}
			if ("number" == typeof n) throw new TypeError("cannot convert number to bigint");
			return "bigint" == typeof n ? t.BigInt(n.toString(10)) : t.BigInt(n);
		}
		var $e, Ve = ($e = t.BigInt(Date.now() % 1e6), function() {
			var e = Date.now(), n = t.BigInt(e), r = t.add(epochMsToNs(e), $e);
			return $e = t.remainder(n, d), t.greaterThan(r, Ce) ? Ce : t.lessThan(r, _e) ? _e : r;
		});
		function DefaultTimeZone() {
			return new Intl.DateTimeFormat().resolvedOptions().timeZone;
		}
		function ComparisonResult(e) {
			return e < 0 ? -1 : e > 0 ? 1 : e;
		}
		function GetOptionsObject(e) {
			if (void 0 === e) return Object.create(null);
			if (IsObject(e) && null !== e) return e;
			throw new TypeError("Options parameter must be an object, not ".concat(null === e ? "null" : "".concat(_typeof(e))));
		}
		function CreateOnePropObject(e, t) {
			var n = Object.create(null);
			return n[e] = t, n;
		}
		function GetOption(e, t, n, r) {
			var a = e[t];
			if (void 0 !== a) {
				if (a = ToString(a), !n.includes(a)) throw new RangeError("".concat(t, " must be one of ").concat(n.join(", "), ", not ").concat(a));
				return a;
			}
			if (r === We) throw new RangeError("".concat(t, " option is required"));
			return r;
		}
		function CanonicalizeCalendar(e) {
			var t = ASCIILowercase(e);
			if (!Be.includes(ASCIILowercase(t))) throw new RangeError("invalid calendar identifier ".concat(t));
			switch (t) {
				case "ethiopic-amete-alem": return "ethioaa";
				case "islamicc": return "islamic-civil";
			}
			return t;
		}
		function ASCIILowercase(e) {
			for (var t = "", n = 0; n < e.length; n++) {
				var r = e.charCodeAt(n);
				t += r >= 65 && r <= 90 ? String.fromCharCode(r + 32) : String.fromCharCode(r);
			}
			return t;
		}
		function ValueOfThrows(e) {
			var t = "PlainMonthDay" === e ? "Temporal.PlainDate.compare(obj1.toPlainDate(year), obj2.toPlainDate(year))" : "Temporal.".concat(e, ".compare(obj1, obj2)");
			throw new TypeError("Do not use built-in arithmetic operators with Temporal objects. " + "When comparing, use ".concat(t, ", not obj1 > obj2. ") + "When coercing to strings, use `${obj}` or String(obj), not '' + obj. When coercing to numbers, use properties or methods of the object, not `+obj`. When concatenating with strings, use `${str}${obj}` or str.concat(obj), not str + obj. In React, coerce to a string before rendering a Temporal object.");
		}
		var Ke = new RegExp("^".concat(le.source, "$")), Xe = new RegExp("^".concat(/([+-])([01][0-9]|2[0-3])(?::?([0-5][0-9])(?::?([0-5][0-9])(?:[.,](\d{1,9}))?)?)?/.source, "$"));
		function bisect(e, t, n) {
			for (var r = t, a = n, o = arguments.length > 3 && void 0 !== arguments[3] ? arguments[3] : e(t), i = arguments.length > 4 && void 0 !== arguments[4] ? arguments[4] : e(n); a - r > 1;) {
				var u = Math.trunc((r + a) / 2), s = e(u);
				s === o ? (r = u, o = s) : s === i && (a = u, i = s);
			}
			return a;
		}
		function arrayFromSet(e) {
			return _toConsumableArray(e);
		}
		function calendarDateWeekOfYear(e, t) {
			if ("gregory" === e || "iso8601" === e) {
				var n = Qe[e], r = t.year, a = n.isoToDate(t, {
					dayOfWeek: !0,
					dayOfYear: !0,
					daysInYear: !0
				}), o = a.dayOfWeek, i = a.dayOfYear, u = a.daysInYear, s = n.getFirstDayOfWeek(), l = n.getMinimalDaysInFirstWeek(), c = (o + 7 - s) % 7, d = (o - i + 7001 - s) % 7, m = Math.floor((i - 1 + d) / 7);
				if (7 - d >= l && ++m, 0 == m) m = function weekNumber(e, t, n, r) {
					var a = (r - e - n + 1) % 7;
					a < 0 && (a += 7);
					var o = Math.floor((n + a - 1) / 7);
					return 7 - a >= t && ++o, o;
				}(s, l, i + n.isoToDate(n.dateAdd(t, { years: -1 }, "constrain"), { daysInYear: !0 }).daysInYear, o), r--;
				else if (i >= u - 5) {
					var h = (c + u - i) % 7;
					h < 0 && (h += 7), 6 - h >= l && i + 7 - c > u && (m = 1, r++);
				}
				return {
					week: m,
					year: r
				};
			}
		}
		function ISODateSurpasses(e, t, n, r, a) {
			if (t !== a.year) {
				if (e * (t - a.year) > 0) return !0;
			} else if (n !== a.month) {
				if (e * (n - a.month) > 0) return !0;
			} else if (r !== a.day && e * (r - a.day) > 0) return !0;
			return !1;
		}
		var Qe = {};
		function nonLeapMonthCodeNumberPart(e) {
			if (!e.startsWith("M")) throw new RangeError("Invalid month code: ".concat(e, ".  Month codes must start with M."));
			var t = +e.slice(1);
			if (Number.isNaN(t)) throw new RangeError("Invalid month code: ".concat(e));
			return t;
		}
		function buildMonthCode(e) {
			var t = arguments.length > 1 && void 0 !== arguments[1] && arguments[1], n = "".concat(e).padStart(2, "0"), r = t ? "L" : "";
			return "M".concat(n).concat(r);
		}
		function resolveNonLunisolarMonth(e) {
			var t = arguments.length > 1 && void 0 !== arguments[1] ? arguments[1] : void 0, n = arguments.length > 2 && void 0 !== arguments[2] ? arguments[2] : 12, r = e.month, a = e.monthCode;
			if (void 0 === a) {
				if (void 0 === r) throw new TypeError("Either month or monthCode are required");
				"reject" === t && RejectToRange(r, 1, n), "constrain" === t && (r = ConstrainToRange(r, 1, n)), a = buildMonthCode(r);
			} else {
				var o = nonLeapMonthCodeNumberPart(a);
				if (a !== buildMonthCode(o)) throw new RangeError("Invalid month code: ".concat(a));
				if (void 0 !== r && r !== o) throw new RangeError("monthCode ".concat(a, " and month ").concat(r, " must match if both are present"));
				if ((r = o) < 1 || r > n) throw new RangeError("Invalid monthCode: ".concat(a));
			}
			return _objectSpread2(_objectSpread2({}, e), {}, {
				month: r,
				monthCode: a
			});
		}
		Qe.iso8601 = {
			resolveFields: function resolveFields(e, t) {
				if (("date" === t || "year-month" === t) && void 0 === e.year) throw new TypeError("year is required");
				if (("date" === t || "month-day" === t) && void 0 === e.day) throw new TypeError("day is required");
				Object.assign(e, resolveNonLunisolarMonth(e));
			},
			dateToISO: function dateToISO(e, t) {
				return RegulateISODate(e.year, e.month, e.day, t);
			},
			monthDayToISOReferenceDate: function monthDayToISOReferenceDate(e, t) {
				var n, r = RegulateISODate(null !== (n = e.year) && void 0 !== n ? n : 1972, e.month, e.day, t);
				return {
					month: r.month,
					day: r.day,
					year: 1972
				};
			},
			extraFields: function extraFields() {
				return [];
			},
			fieldKeysToIgnore: function fieldKeysToIgnore(e) {
				for (var t = /* @__PURE__ */ new Set(), n = 0; n < e.length; n++) {
					var r = e[n];
					t.add(r), "month" === r ? t.add("monthCode") : "monthCode" === r && t.add("month");
				}
				return arrayFromSet(t);
			},
			dateAdd: function dateAdd(e, t, n) {
				var r = t.years, a = void 0 === r ? 0 : r, o = t.months, i = void 0 === o ? 0 : o, u = t.weeks, s = void 0 === u ? 0 : u, l = t.days, c = void 0 === l ? 0 : l, d = e.year, m = e.month, h = e.day, f = BalanceISOYearMonth(d += a, m += i), p = RegulateISODate(d = f.year, m = f.month, h, n);
				return d = p.year, m = p.month, h = p.day, BalanceISODate(d, m, h += c + 7 * s);
			},
			dateUntil: function dateUntil(e, t, n) {
				var r = -CompareISODate(e, t);
				if (0 === r) return {
					years: 0,
					months: 0,
					weeks: 0,
					days: 0
				};
				var a, o = 0, i = 0;
				if ("year" === n || "month" === n) {
					var u = t.year - e.year;
					for (0 !== u && (u -= r); !ISODateSurpasses(r, e.year + u, e.month, e.day, t);) o = u, u += r;
					var s = r;
					for (a = BalanceISOYearMonth(e.year + o, e.month + s); !ISODateSurpasses(r, a.year, a.month, e.day, t);) i = s, s += r, a = BalanceISOYearMonth(a.year, a.month + r);
					"month" === n && (i += 12 * o, o = 0);
				}
				var l = ConstrainISODate((a = BalanceISOYearMonth(e.year + o, e.month + i)).year, a.month, e.day), c = 0, d = ISODateToEpochDays(t.year, t.month - 1, t.day) - ISODateToEpochDays(l.year, l.month - 1, l.day);
				return "week" === n && (c = Math.trunc(d / 7), d %= 7), {
					years: o,
					months: i,
					weeks: c,
					days: d
				};
			},
			isoToDate: function isoToDate(e, t) {
				var n = e.year, r = e.month, a = e.day, o = {
					era: void 0,
					eraYear: void 0,
					year: n,
					month: r,
					day: a,
					daysInWeek: 7,
					monthsInYear: 12
				};
				if (t.monthCode && (o.monthCode = buildMonthCode(r)), t.dayOfWeek) {
					var i = r + (r < 3 ? 10 : -2), u = n - (r < 3 ? 1 : 0), s = Math.floor(u / 100), l = u - 100 * s, c = (a + Math.floor(2.6 * i - .2) + (l + Math.floor(l / 4)) + (Math.floor(s / 4) - 2 * s)) % 7;
					o.dayOfWeek = c + (c <= 0 ? 7 : 0);
				}
				if (t.dayOfYear) {
					for (var d = a, m = r - 1; m > 0; m--) d += ISODaysInMonth(n, m);
					o.dayOfYear = d;
				}
				return t.weekOfYear && (o.weekOfYear = calendarDateWeekOfYear("iso8601", {
					year: n,
					month: r,
					day: a
				})), t.daysInMonth && (o.daysInMonth = ISODaysInMonth(n, r)), (t.daysInYear || t.inLeapYear) && (o.inLeapYear = LeapYear(n), o.daysInYear = o.inLeapYear ? 366 : 365), o;
			},
			getFirstDayOfWeek: function getFirstDayOfWeek() {
				return 1;
			},
			getMinimalDaysInFirstWeek: function getMinimalDaysInFirstWeek() {
				return 4;
			}
		};
		var et = function() {
			function OneObjectCache(e) {
				if (_classCallCheck(this, OneObjectCache), this.map = /* @__PURE__ */ new Map(), this.calls = 0, this.hits = 0, this.misses = 0, void 0 !== e) {
					var t, n = 0, r = _createForOfIteratorHelper(e.map.entries());
					try {
						for (r.s(); !(t = r.n()).done;) {
							var a, o = t.value;
							if (++n > OneObjectCache.MAX_CACHE_ENTRIES) break;
							(a = this.map).set.apply(a, _toConsumableArray(o));
						}
					} catch (e) {
						r.e(e);
					} finally {
						r.f();
					}
				}
			}
			return _createClass(OneObjectCache, [
				{
					key: "get",
					value: function get(e) {
						var t = this.map.get(e);
						return t && (this.hits++, this.report()), this.calls++, t;
					}
				},
				{
					key: "set",
					value: function set(e, t) {
						this.map.set(e, t), this.misses++, this.report();
					}
				},
				{
					key: "report",
					value: function report() {}
				},
				{
					key: "setObject",
					value: function setObject(e) {
						if (OneObjectCache.objectMap.get(e)) throw new RangeError("object already cached");
						OneObjectCache.objectMap.set(e, this), this.report();
					}
				}
			], [{
				key: "getCacheForObject",
				value: function getCacheForObject(e) {
					var t = OneObjectCache.objectMap.get(e);
					return t || (t = new OneObjectCache(), OneObjectCache.objectMap.set(e, t)), t;
				}
			}]), OneObjectCache;
		}();
		function toUtcIsoDateString(e) {
			var t = e.isoYear, n = e.isoMonth, r = e.isoDay, a = ISOYearString(t), o = ISODateTimePartString(n), i = ISODateTimePartString(r);
			return "".concat(a, "-").concat(o, "-").concat(i, "T00:00Z");
		}
		function simpleDateDiff(e, t) {
			return {
				years: e.year - t.year,
				months: e.month - t.month,
				days: e.day - t.day
			};
		}
		et.objectMap = /* @__PURE__ */ new WeakMap(), et.MAX_CACHE_ENTRIES = 1e3;
		var tt = function() {
			function HelperBase() {
				_classCallCheck(this, HelperBase), this.eras = [], this.hasEra = !1, this.erasBeginMidYear = !1;
			}
			return _createClass(HelperBase, [
				{
					key: "getFormatter",
					value: function getFormatter() {
						return void 0 === this.formatter && (this.formatter = new Intl.DateTimeFormat("en-US-u-ca-".concat(this.id), {
							day: "numeric",
							month: "numeric",
							year: "numeric",
							era: "short",
							timeZone: "UTC"
						})), this.formatter;
					}
				},
				{
					key: "getCalendarParts",
					value: function getCalendarParts(e) {
						var t = this.getFormatter(), n = new Date(e);
						if ("-271821-04-19T00:00Z" === e) {
							var r = t.resolvedOptions();
							t = new Intl.DateTimeFormat(r.locale, _objectSpread2(_objectSpread2({}, r), {}, { timeZone: "Etc/GMT+1" })), n = /* @__PURE__ */ new Date("-271821-04-20T00:00Z");
						}
						try {
							return t.formatToParts(n);
						} catch (t) {
							throw new RangeError("Invalid ISO date: ".concat(e));
						}
					}
				},
				{
					key: "isoToCalendarDate",
					value: function isoToCalendarDate(e, t) {
						var n = this, r = e.year, a = e.month, o = e.day, i = JSON.stringify({
							func: "isoToCalendarDate",
							isoYear: r,
							isoMonth: a,
							isoDay: o,
							id: this.id
						}), u = t.get(i);
						if (u) return u;
						for (var s = toUtcIsoDateString({
							isoYear: r,
							isoMonth: a,
							isoDay: o
						}), l = this.getCalendarParts(s), c = {}, d = 0; d < l.length; d++) {
							var m = l[d], h = m.type, f = m.value;
							if ("year" !== h && "relatedYear" !== h || (this.hasEra ? c.eraYear = +f : c.year = +f), "month" === h) {
								var p = /^([0-9]*)(.*?)$/.exec(f);
								if (!p || 3 != p.length || !p[1] && !p[2]) throw new RangeError("Unexpected month: ".concat(f));
								if (c.month = p[1] ? +p[1] : 1, c.month < 1) throw new RangeError("Invalid month ".concat(f, " from ").concat(s, "[u-ca-").concat(this.id, "]") + " (probably due to https://bugs.chromium.org/p/v8/issues/detail?id=10527)");
								if (c.month > 13) throw new RangeError("Invalid month ".concat(f, " from ").concat(s, "[u-ca-").concat(this.id, "]") + " (probably due to https://bugs.chromium.org/p/v8/issues/detail?id=10529)");
								p[2] && (c.monthExtra = p[2]);
							}
							"day" === h && (c.day = +f), this.hasEra && "era" === h && null != f && "" !== f && (c.era = f.split(" (")[0].normalize("NFD").replace(/(?:[\0-\x1F!-,\.\/:-@\[-`\{-\xA9\xAB-\xB4\xB6-\xB9\xBB-\xBF\xD7\xF7\u02C2-\u02C5\u02D2-\u02DF\u02E5-\u02EB\u02ED\u02EF-\u036F\u0375\u0378\u0379\u037E\u0380-\u0385\u0387\u038B\u038D\u03A2\u03F6\u0482-\u0489\u0530\u0557\u0558\u055A-\u055F\u0589-\u05CF\u05EB-\u05EE\u05F3-\u061F\u064B-\u066D\u0670\u06D4\u06D6-\u06E4\u06E7-\u06ED\u06F0-\u06F9\u06FD\u06FE\u0700-\u070F\u0711\u0730-\u074C\u07A6-\u07B0\u07B2-\u07C9\u07EB-\u07F3\u07F6-\u07F9\u07FB-\u07FF\u0816-\u0819\u081B-\u0823\u0825-\u0827\u0829-\u083F\u0859-\u085F\u086B-\u086F\u0888\u088F-\u089F\u08CA-\u0903\u093A-\u093C\u093E-\u094F\u0951-\u0957\u0962-\u0970\u0981-\u0984\u098D\u098E\u0991\u0992\u09A9\u09B1\u09B3-\u09B5\u09BA-\u09BC\u09BE-\u09CD\u09CF-\u09DB\u09DE\u09E2-\u09EF\u09F2-\u09FB\u09FD-\u0A04\u0A0B-\u0A0E\u0A11\u0A12\u0A29\u0A31\u0A34\u0A37\u0A3A-\u0A58\u0A5D\u0A5F-\u0A71\u0A75-\u0A84\u0A8E\u0A92\u0AA9\u0AB1\u0AB4\u0ABA-\u0ABC\u0ABE-\u0ACF\u0AD1-\u0ADF\u0AE2-\u0AF8\u0AFA-\u0B04\u0B0D\u0B0E\u0B11\u0B12\u0B29\u0B31\u0B34\u0B3A-\u0B3C\u0B3E-\u0B5B\u0B5E\u0B62-\u0B70\u0B72-\u0B82\u0B84\u0B8B-\u0B8D\u0B91\u0B96-\u0B98\u0B9B\u0B9D\u0BA0-\u0BA2\u0BA5-\u0BA7\u0BAB-\u0BAD\u0BBA-\u0BCF\u0BD1-\u0C04\u0C0D\u0C11\u0C29\u0C3A-\u0C3C\u0C3E-\u0C57\u0C5B\u0C5C\u0C5E\u0C5F\u0C62-\u0C7F\u0C81-\u0C84\u0C8D\u0C91\u0CA9\u0CB4\u0CBA-\u0CBC\u0CBE-\u0CDC\u0CDF\u0CE2-\u0CF0\u0CF3-\u0D03\u0D0D\u0D11\u0D3B\u0D3C\u0D3E-\u0D4D\u0D4F-\u0D53\u0D57-\u0D5E\u0D62-\u0D79\u0D80-\u0D84\u0D97-\u0D99\u0DB2\u0DBC\u0DBE\u0DBF\u0DC7-\u0E00\u0E31\u0E34-\u0E3F\u0E47-\u0E80\u0E83\u0E85\u0E8B\u0EA4\u0EA6\u0EB1\u0EB4-\u0EBC\u0EBE\u0EBF\u0EC5\u0EC7-\u0EDB\u0EE0-\u0EFF\u0F01-\u0F3F\u0F48\u0F6D-\u0F87\u0F8D-\u0FFF\u102B-\u103E\u1040-\u104F\u1056-\u1059\u105E-\u1060\u1062-\u1064\u1067-\u106D\u1071-\u1074\u1082-\u108D\u108F-\u109F\u10C6\u10C8-\u10CC\u10CE\u10CF\u10FB\u1249\u124E\u124F\u1257\u1259\u125E\u125F\u1289\u128E\u128F\u12B1\u12B6\u12B7\u12BF\u12C1\u12C6\u12C7\u12D7\u1311\u1316\u1317\u135B-\u137F\u1390-\u139F\u13F6\u13F7\u13FE-\u1400\u166D\u166E\u1680\u169B-\u169F\u16EB-\u16F0\u16F9-\u16FF\u1712-\u171E\u1732-\u173F\u1752-\u175F\u176D\u1771-\u177F\u17B4-\u17D6\u17D8-\u17DB\u17DD-\u181F\u1879-\u187F\u1885\u1886\u18A9\u18AB-\u18AF\u18F6-\u18FF\u191F-\u194F\u196E\u196F\u1975-\u197F\u19AC-\u19AF\u19CA-\u19FF\u1A17-\u1A1F\u1A55-\u1AA6\u1AA8-\u1B04\u1B34-\u1B44\u1B4D-\u1B82\u1BA1-\u1BAD\u1BB0-\u1BB9\u1BE6-\u1BFF\u1C24-\u1C4C\u1C50-\u1C59\u1C7E\u1C7F\u1C89-\u1C8F\u1CBB\u1CBC\u1CC0-\u1CE8\u1CED\u1CF4\u1CF7-\u1CF9\u1CFB-\u1CFF\u1DC0-\u1DFF\u1F16\u1F17\u1F1E\u1F1F\u1F46\u1F47\u1F4E\u1F4F\u1F58\u1F5A\u1F5C\u1F5E\u1F7E\u1F7F\u1FB5\u1FBD\u1FBF-\u1FC1\u1FC5\u1FCD-\u1FCF\u1FD4\u1FD5\u1FDC-\u1FDF\u1FED-\u1FF1\u1FF5\u1FFD-\u2070\u2072-\u207E\u2080-\u208F\u209D-\u2101\u2103-\u2106\u2108\u2109\u2114\u2116-\u2118\u211E-\u2123\u2125\u2127\u2129\u212E\u213A\u213B\u2140-\u2144\u214A-\u214D\u214F-\u2182\u2185-\u2BFF\u2CE5-\u2CEA\u2CEF-\u2CF1\u2CF4-\u2CFF\u2D26\u2D28-\u2D2C\u2D2E\u2D2F\u2D68-\u2D6E\u2D70-\u2D7F\u2D97-\u2D9F\u2DA7\u2DAF\u2DB7\u2DBF\u2DC7\u2DCF\u2DD7\u2DDF-\u2E2E\u2E30-\u3004\u3007-\u3030\u3036-\u303A\u303D-\u3040\u3097-\u309C\u30A0\u30FB\u3100-\u3104\u3130\u318F-\u319F\u31C0-\u31EF\u3200-\u33FF\u4DC0-\u4DFF\uA48D-\uA4CF\uA4FE\uA4FF\uA60D-\uA60F\uA620-\uA629\uA62C-\uA63F\uA66F-\uA67E\uA69E\uA69F\uA6E6-\uA716\uA720\uA721\uA789\uA78A\uA7CB-\uA7CF\uA7D2\uA7D4\uA7DA-\uA7F1\uA802\uA806\uA80B\uA823-\uA83F\uA874-\uA881\uA8B4-\uA8F1\uA8F8-\uA8FA\uA8FC\uA8FF-\uA909\uA926-\uA92F\uA947-\uA95F\uA97D-\uA983\uA9B3-\uA9CE\uA9D0-\uA9DF\uA9E5\uA9F0-\uA9F9\uA9FF\uAA29-\uAA3F\uAA43\uAA4C-\uAA5F\uAA77-\uAA79\uAA7B-\uAA7D\uAAB0\uAAB2-\uAAB4\uAAB7\uAAB8\uAABE\uAABF\uAAC1\uAAC3-\uAADA\uAADE\uAADF\uAAEB-\uAAF1\uAAF5-\uAB00\uAB07\uAB08\uAB0F\uAB10\uAB17-\uAB1F\uAB27\uAB2F\uAB5B\uAB6A-\uAB6F\uABE3-\uABFF\uD7A4-\uD7AF\uD7C7-\uD7CA\uD7FC-\uD7FF\uE000-\uF8FF\uFA6E\uFA6F\uFADA-\uFAFF\uFB07-\uFB12\uFB18-\uFB1C\uFB1E\uFB29\uFB37\uFB3D\uFB3F\uFB42\uFB45\uFBB2-\uFBD2\uFD3E-\uFD4F\uFD90\uFD91\uFDC8-\uFDEF\uFDFC-\uFE6F\uFE75\uFEFD-\uFF20\uFF3B-\uFF40\uFF5B-\uFF65\uFFBF-\uFFC1\uFFC8\uFFC9\uFFD0\uFFD1\uFFD8\uFFD9\uFFDD-\uFFFF]|\uD800[\uDC0C\uDC27\uDC3B\uDC3E\uDC4E\uDC4F\uDC5E-\uDC7F\uDCFB-\uDE7F\uDE9D-\uDE9F\uDED1-\uDEFF\uDF20-\uDF2C\uDF41\uDF4A-\uDF4F\uDF76-\uDF7F\uDF9E\uDF9F\uDFC4-\uDFC7\uDFD0-\uDFFF]|\uD801[\uDC9E-\uDCAF\uDCD4-\uDCD7\uDCFC-\uDCFF\uDD28-\uDD2F\uDD64-\uDD6F\uDD7B\uDD8B\uDD93\uDD96\uDDA2\uDDB2\uDDBA\uDDBD-\uDDFF\uDF37-\uDF3F\uDF56-\uDF5F\uDF68-\uDF7F\uDF86\uDFB1\uDFBB-\uDFFF]|\uD802[\uDC06\uDC07\uDC09\uDC36\uDC39-\uDC3B\uDC3D\uDC3E\uDC56-\uDC5F\uDC77-\uDC7F\uDC9F-\uDCDF\uDCF3\uDCF6-\uDCFF\uDD16-\uDD1F\uDD3A-\uDD7F\uDDB8-\uDDBD\uDDC0-\uDDFF\uDE01-\uDE0F\uDE14\uDE18\uDE36-\uDE5F\uDE7D-\uDE7F\uDE9D-\uDEBF\uDEC8\uDEE5-\uDEFF\uDF36-\uDF3F\uDF56-\uDF5F\uDF73-\uDF7F\uDF92-\uDFFF]|\uD803[\uDC49-\uDC7F\uDCB3-\uDCBF\uDCF3-\uDCFF\uDD24-\uDE7F\uDEAA-\uDEAF\uDEB2-\uDEFF\uDF1D-\uDF26\uDF28-\uDF2F\uDF46-\uDF6F\uDF82-\uDFAF\uDFC5-\uDFDF\uDFF7-\uDFFF]|\uD804[\uDC00-\uDC02\uDC38-\uDC70\uDC73\uDC74\uDC76-\uDC82\uDCB0-\uDCCF\uDCE9-\uDD02\uDD27-\uDD43\uDD45\uDD46\uDD48-\uDD4F\uDD73-\uDD75\uDD77-\uDD82\uDDB3-\uDDC0\uDDC5-\uDDD9\uDDDB\uDDDD-\uDDFF\uDE12\uDE2C-\uDE3E\uDE41-\uDE7F\uDE87\uDE89\uDE8E\uDE9E\uDEA9-\uDEAF\uDEDF-\uDF04\uDF0D\uDF0E\uDF11\uDF12\uDF29\uDF31\uDF34\uDF3A-\uDF3C\uDF3E-\uDF4F\uDF51-\uDF5C\uDF62-\uDFFF]|\uD805[\uDC35-\uDC46\uDC4B-\uDC5E\uDC62-\uDC7F\uDCB0-\uDCC3\uDCC6\uDCC8-\uDD7F\uDDAF-\uDDD7\uDDDC-\uDDFF\uDE30-\uDE43\uDE45-\uDE7F\uDEAB-\uDEB7\uDEB9-\uDEFF\uDF1B-\uDF3F\uDF47-\uDFFF]|\uD806[\uDC2C-\uDC9F\uDCE0-\uDCFE\uDD07\uDD08\uDD0A\uDD0B\uDD14\uDD17\uDD30-\uDD3E\uDD40\uDD42-\uDD9F\uDDA8\uDDA9\uDDD1-\uDDE0\uDDE2\uDDE4-\uDDFF\uDE01-\uDE0A\uDE33-\uDE39\uDE3B-\uDE4F\uDE51-\uDE5B\uDE8A-\uDE9C\uDE9E-\uDEAF\uDEF9-\uDFFF]|\uD807[\uDC09\uDC2F-\uDC3F\uDC41-\uDC71\uDC90-\uDCFF\uDD07\uDD0A\uDD31-\uDD45\uDD47-\uDD5F\uDD66\uDD69\uDD8A-\uDD97\uDD99-\uDEDF\uDEF3-\uDF01\uDF03\uDF11\uDF34-\uDFAF\uDFB1-\uDFFF]|\uD808[\uDF9A-\uDFFF]|\uD809[\uDC00-\uDC7F\uDD44-\uDFFF]|[\uD80A\uD80E-\uD810\uD812-\uD819\uD824-\uD82A\uD82D\uD82E\uD830-\uD834\uD836\uD83C-\uD83F\uD87B-\uD87D\uD87F\uD889-\uDBFF][\uDC00-\uDFFF]|\uD80B[\uDC00-\uDF8F\uDFF1-\uDFFF]|\uD80D[\uDC30-\uDC40\uDC47-\uDFFF]|\uD811[\uDE47-\uDFFF]|\uD81A[\uDE39-\uDE3F\uDE5F-\uDE6F\uDEBF-\uDECF\uDEEE-\uDEFF\uDF30-\uDF3F\uDF44-\uDF62\uDF78-\uDF7C\uDF90-\uDFFF]|\uD81B[\uDC00-\uDE3F\uDE80-\uDEFF\uDF4B-\uDF4F\uDF51-\uDF92\uDFA0-\uDFDF\uDFE2\uDFE4-\uDFFF]|\uD821[\uDFF8-\uDFFF]|\uD823[\uDCD6-\uDCFF\uDD09-\uDFFF]|\uD82B[\uDC00-\uDFEF\uDFF4\uDFFC\uDFFF]|\uD82C[\uDD23-\uDD31\uDD33-\uDD4F\uDD53\uDD54\uDD56-\uDD63\uDD68-\uDD6F\uDEFC-\uDFFF]|\uD82F[\uDC6B-\uDC6F\uDC7D-\uDC7F\uDC89-\uDC8F\uDC9A-\uDFFF]|\uD835[\uDC55\uDC9D\uDCA0\uDCA1\uDCA3\uDCA4\uDCA7\uDCA8\uDCAD\uDCBA\uDCBC\uDCC4\uDD06\uDD0B\uDD0C\uDD15\uDD1D\uDD3A\uDD3F\uDD45\uDD47-\uDD49\uDD51\uDEA6\uDEA7\uDEC1\uDEDB\uDEFB\uDF15\uDF35\uDF4F\uDF6F\uDF89\uDFA9\uDFC3\uDFCC-\uDFFF]|\uD837[\uDC00-\uDEFF\uDF1F-\uDF24\uDF2B-\uDFFF]|\uD838[\uDC00-\uDC2F\uDC6E-\uDCFF\uDD2D-\uDD36\uDD3E-\uDD4D\uDD4F-\uDE8F\uDEAE-\uDEBF\uDEEC-\uDFFF]|\uD839[\uDC00-\uDCCF\uDCEC-\uDFDF\uDFE7\uDFEC\uDFEF\uDFFF]|\uD83A[\uDCC5-\uDCFF\uDD44-\uDD4A\uDD4C-\uDFFF]|\uD83B[\uDC00-\uDDFF\uDE04\uDE20\uDE23\uDE25\uDE26\uDE28\uDE33\uDE38\uDE3A\uDE3C-\uDE41\uDE43-\uDE46\uDE48\uDE4A\uDE4C\uDE50\uDE53\uDE55\uDE56\uDE58\uDE5A\uDE5C\uDE5E\uDE60\uDE63\uDE65\uDE66\uDE6B\uDE73\uDE78\uDE7D\uDE7F\uDE8A\uDE9C-\uDEA0\uDEA4\uDEAA\uDEBC-\uDFFF]|\uD869[\uDEE0-\uDEFF]|\uD86D[\uDF3A-\uDF3F]|\uD86E[\uDC1E\uDC1F]|\uD873[\uDEA2-\uDEAF]|\uD87A[\uDFE1-\uDFFF]|\uD87E[\uDE1E-\uDFFF]|\uD884[\uDF4B-\uDF4F]|\uD888[\uDFB0-\uDFFF]|[\uD800-\uDBFF](?![\uDC00-\uDFFF])|(?:[^\uD800-\uDBFF]|^)[\uDC00-\uDFFF])/g, "").replace(/ /g, "-").toLowerCase());
						}
						if (this.hasEra && void 0 === c.eraYear) throw new RangeError("Intl.DateTimeFormat.formatToParts lacks relatedYear in ".concat(this.id, " calendar. Try Node 14+ or modern browsers."));
						if (this.hasEra) {
							var v = this.eras.find((function(e) {
								return c.era === e.genericName;
							}));
							v && (c.era = v.code);
						}
						if (this.reviseIntlEra) {
							var D = this.reviseIntlEra(c, e), g = D.era, y = D.eraYear;
							c.era = g, c.eraYear = y;
						}
						this.checkIcuBugs && this.checkIcuBugs(e);
						var T = this.adjustCalendarDate(c, t, "constrain", !0);
						if (void 0 === T.year) throw new RangeError("Missing year converting ".concat(JSON.stringify(e)));
						if (void 0 === T.month) throw new RangeError("Missing month converting ".concat(JSON.stringify(e)));
						if (void 0 === T.day) throw new RangeError("Missing day converting ".concat(JSON.stringify(e)));
						return t.set(i, T), ["constrain", "reject"].forEach((function cacheReverse(r) {
							var a = JSON.stringify({
								func: "calendarToIsoDate",
								year: T.year,
								month: T.month,
								day: T.day,
								overflow: r,
								id: n.id
							});
							t.set(a, e);
						})), T;
					}
				},
				{
					key: "validateCalendarDate",
					value: function validateCalendarDate(e) {
						var t = e.month, n = e.year, r = e.day, a = e.eraYear, o = e.monthCode;
						if (void 0 !== e.monthExtra) throw new RangeError("Unexpected `monthExtra` value");
						if (void 0 === n && void 0 === a) throw new TypeError("year or eraYear is required");
						if (void 0 === t && void 0 === o) throw new TypeError("month or monthCode is required");
						if (void 0 === r) throw new RangeError("Missing day");
						if (void 0 !== o) {
							if ("string" != typeof o) throw new RangeError("monthCode must be a string, not ".concat(_typeof(o)));
							if (!/^M([01]?\d)(L?)$/.test(o)) throw new RangeError("Invalid monthCode: ".concat(o));
						}
						if (this.hasEra && void 0 === e.era != (void 0 === e.eraYear)) throw new TypeError("properties era and eraYear must be provided together");
					}
				},
				{
					key: "adjustCalendarDate",
					value: function adjustCalendarDate(e) {
						var t = arguments.length > 1 && void 0 !== arguments[1] ? arguments[1] : void 0, n = arguments.length > 2 && void 0 !== arguments[2] ? arguments[2] : "constrain";
						if ("lunisolar" === this.calendarType) throw new RangeError("Override required for lunisolar calendars");
						var r = e;
						this.validateCalendarDate(r);
						var a = this.monthsInYear(r, t), o = r.month, i = r.monthCode, u = resolveNonLunisolarMonth(r, n, a);
						return o = u.month, i = u.monthCode, _objectSpread2(_objectSpread2({}, r), {}, {
							month: o,
							monthCode: i
						});
					}
				},
				{
					key: "regulateMonthDayNaive",
					value: function regulateMonthDayNaive(e, t, n) {
						var r = this.monthsInYear(e, n), a = e.month, o = e.day;
						return "reject" === t ? (RejectToRange(a, 1, r), RejectToRange(o, 1, this.maximumMonthLength(e))) : (a = ConstrainToRange(a, 1, r), o = ConstrainToRange(o, 1, this.maximumMonthLength(_objectSpread2(_objectSpread2({}, e), {}, { month: a })))), _objectSpread2(_objectSpread2({}, e), {}, {
							month: a,
							day: o
						});
					}
				},
				{
					key: "calendarToIsoDate",
					value: function calendarToIsoDate(e) {
						var t, n = this, r = arguments.length > 1 && void 0 !== arguments[1] ? arguments[1] : "constrain", a = arguments.length > 2 ? arguments[2] : void 0, o = e, i = this.adjustCalendarDate(e, a, r, !1), u = i = this.regulateMonthDayNaive(i, r, a), s = u.year, l = u.month, c = u.day, d = JSON.stringify({
							func: "calendarToIsoDate",
							year: s,
							month: l,
							day: c,
							overflow: r,
							id: this.id
						}), m = a.get(d);
						if (m) return m;
						if (void 0 !== o.year && void 0 !== o.month && void 0 !== o.day && (o.year !== i.year || o.month !== i.month || o.day !== i.day) && (t = JSON.stringify({
							func: "calendarToIsoDate",
							year: o.year,
							month: o.month,
							day: o.day,
							overflow: r,
							id: this.id
						}), m = a.get(t))) return m;
						var h = this.estimateIsoDate({
							year: s,
							month: l,
							day: c
						}), f = function calculateSameMonthResult(e) {
							var t = n.addDaysIso(h, e);
							if (i.day > n.minimumMonthLength(i)) for (var o = n.isoToCalendarDate(t, a); o.month !== l || o.year !== s;) {
								if ("reject" === r) throw new RangeError("day ".concat(c, " does not exist in month ").concat(l, " of year ").concat(s));
								t = n.addDaysIso(t, -1), o = n.isoToCalendarDate(t, a);
							}
							return t;
						}, p = 0, v = this.isoToCalendarDate(h, a), D = simpleDateDiff(i, v);
						if (0 !== D.years || 0 !== D.months || 0 !== D.days) {
							var g = 365 * D.years + 30 * D.months + D.days;
							h = this.addDaysIso(h, g), v = this.isoToCalendarDate(h, a), 0 === (D = simpleDateDiff(i, v)).years && 0 === D.months ? h = f(D.days) : p = this.compareCalendarDates(i, v);
						}
						for (var y = 8; p;) {
							h = this.addDaysIso(h, p * y);
							var T = v;
							v = this.isoToCalendarDate(h, a);
							var S = p;
							if (p = this.compareCalendarDates(i, v)) {
								if (0 === (D = simpleDateDiff(i, v)).years && 0 === D.months) h = f(D.days), p = 0;
								else if (S && p !== S) if (y > 1) y /= 2;
								else {
									if ("reject" === r) throw new RangeError("Can't find ISO date from calendar date: ".concat(JSON.stringify(_objectSpread2({}, o))));
									this.compareCalendarDates(v, T) > 0 && (h = this.addDaysIso(h, -1)), p = 0;
								}
							}
						}
						if (a.set(d, h), t && a.set(t, h), void 0 === i.year || void 0 === i.month || void 0 === i.day || void 0 === i.monthCode || this.hasEra && (void 0 === i.era || void 0 === i.eraYear)) throw new RangeError("Unexpected missing property");
						return h;
					}
				},
				{
					key: "compareCalendarDates",
					value: function compareCalendarDates(e, t) {
						return e.year !== t.year ? ComparisonResult(e.year - t.year) : e.month !== t.month ? ComparisonResult(e.month - t.month) : e.day !== t.day ? ComparisonResult(e.day - t.day) : 0;
					}
				},
				{
					key: "regulateDate",
					value: function regulateDate(e) {
						var t = arguments.length > 1 && void 0 !== arguments[1] ? arguments[1] : "constrain", n = arguments.length > 2 ? arguments[2] : void 0, r = this.calendarToIsoDate(e, t, n);
						return this.isoToCalendarDate(r, n);
					}
				},
				{
					key: "addDaysIso",
					value: function addDaysIso(e, t) {
						return BalanceISODate(e.year, e.month, e.day + t);
					}
				},
				{
					key: "addDaysCalendar",
					value: function addDaysCalendar(e, t, n) {
						var r = this.calendarToIsoDate(e, "constrain", n), a = this.addDaysIso(r, t);
						return this.isoToCalendarDate(a, n);
					}
				},
				{
					key: "addMonthsCalendar",
					value: function addMonthsCalendar(e, t, n, r) {
						for (var a = e, o = a.day, i = 0, u = Math.abs(t); i < u; i++) {
							var s = a.month, l = a, c = t < 0 ? -Math.max(o, this.daysInPreviousMonth(a, r)) : this.daysInMonth(a, r), d = this.calendarToIsoDate(a, "constrain", r), m = this.addDaysIso(d, c);
							if (a = this.isoToCalendarDate(m, r), t > 0) for (var h = this.monthsInYear(l, r); a.month - 1 != s % h;) m = this.addDaysIso(m, -1), a = this.isoToCalendarDate(m, r);
							a.day !== o && (a = this.regulateDate(_objectSpread2(_objectSpread2({}, a), {}, { day: o }), "constrain", r));
						}
						if ("reject" === n && a.day !== o) throw new RangeError("Day ".concat(o, " does not exist in resulting calendar month"));
						return a;
					}
				},
				{
					key: "addCalendar",
					value: function addCalendar(e, t, n, r) {
						var a = t.years, o = void 0 === a ? 0 : a, i = t.months, u = void 0 === i ? 0 : i, s = t.weeks, l = void 0 === s ? 0 : s, c = t.days, d = void 0 === c ? 0 : c, m = e.year, h = e.day, f = e.monthCode, p = this.adjustCalendarDate({
							year: m + o,
							monthCode: f,
							day: h
						}, r), v = this.addMonthsCalendar(p, u, n, r), D = d + 7 * l;
						return this.addDaysCalendar(v, D, r);
					}
				},
				{
					key: "untilCalendar",
					value: function untilCalendar(e, t, n, r) {
						var a = 0, o = 0, i = 0, u = 0;
						switch (n) {
							case "day":
								a = this.calendarDaysUntil(e, t, r);
								break;
							case "week":
								var s = this.calendarDaysUntil(e, t, r);
								o = (s - (a = s % 7)) / 7;
								break;
							case "month":
							case "year":
								var l = this.compareCalendarDates(t, e);
								if (!l) return {
									years: 0,
									months: 0,
									weeks: 0,
									days: 0
								};
								var c = t.year - e.year, d = t.day - e.day;
								if ("year" === n && c) {
									var m = 0;
									t.monthCode > e.monthCode && (m = 1), t.monthCode < e.monthCode && (m = -1), m || (m = Math.sign(d)), u = m * l < 0 ? c - l : c;
								}
								var h, f = u ? this.addCalendar(e, { years: u }, "constrain", r) : e;
								do
									i += l, h = f, (f = this.addMonthsCalendar(h, l, "constrain", r)).day !== e.day && (f = this.regulateDate(_objectSpread2(_objectSpread2({}, f), {}, { day: e.day }), "constrain", r));
								while (this.compareCalendarDates(t, f) * l >= 0);
								i -= l, a = this.calendarDaysUntil(h, t, r);
						}
						return {
							years: u,
							months: i,
							weeks: o,
							days: a
						};
					}
				},
				{
					key: "daysInMonth",
					value: function daysInMonth(e, t) {
						var n = e.day, r = this.maximumMonthLength(e), a = this.minimumMonthLength(e);
						if (a === r) return a;
						var o = n <= r - a ? r : a, i = this.calendarToIsoDate(e, "constrain", t), u = this.addDaysIso(i, o), s = this.isoToCalendarDate(u, t), l = this.addDaysIso(u, -s.day);
						return this.isoToCalendarDate(l, t).day;
					}
				},
				{
					key: "daysInPreviousMonth",
					value: function daysInPreviousMonth(e, t) {
						var n = e.day, r = e.month, a = e.year, o = {
							year: r > 1 ? a : a - 1,
							month: r,
							day: 1
						}, i = r > 1 ? r - 1 : this.monthsInYear(o, t);
						o = _objectSpread2(_objectSpread2({}, o), {}, { month: i });
						var u = this.minimumMonthLength(o), s = this.maximumMonthLength(o);
						if (u === s) return s;
						var l = this.calendarToIsoDate(e, "constrain", t), c = this.addDaysIso(l, -n);
						return this.isoToCalendarDate(c, t).day;
					}
				},
				{
					key: "startOfCalendarYear",
					value: function startOfCalendarYear(e) {
						return {
							year: e.year,
							month: 1,
							monthCode: "M01",
							day: 1
						};
					}
				},
				{
					key: "startOfCalendarMonth",
					value: function startOfCalendarMonth(e) {
						return {
							year: e.year,
							month: e.month,
							day: 1
						};
					}
				},
				{
					key: "calendarDaysUntil",
					value: function calendarDaysUntil(e, t, n) {
						var r = this.calendarToIsoDate(e, "constrain", n), a = this.calendarToIsoDate(t, "constrain", n);
						return ISODateToEpochDays(a.year, a.month - 1, a.day) - ISODateToEpochDays(r.year, r.month - 1, r.day);
					}
				},
				{
					key: "monthDaySearchStartYear",
					value: function monthDaySearchStartYear(e, t) {
						return 1972;
					}
				},
				{
					key: "monthDayFromFields",
					value: function monthDayFromFields(e, t, n) {
						var r, a, o, i, u, s = e.era, l = e.eraYear, c = e.year, d = e.month, m = e.monthCode, h = e.day;
						if (void 0 !== d && void 0 === c && (!this.hasEra || void 0 === s || void 0 === l)) throw new TypeError("when month is present, year (or era and eraYear) are required");
						if (void 0 === m || void 0 !== c || this.hasEra && void 0 !== l) {
							var f = this.isoToCalendarDate(this.calendarToIsoDate(e, t, n), n);
							m = f.monthCode, h = f.day;
						}
						for (var p = {
							year: this.monthDaySearchStartYear(m, h),
							month: 12,
							day: 31
						}, v = this.isoToCalendarDate(p, n), D = v.monthCode > m || v.monthCode === m && v.day >= h ? v.year : v.year - 1, g = 0; g < 20; g++) {
							var y = this.adjustCalendarDate({
								day: h,
								monthCode: m,
								year: D - g
							}, n), T = this.calendarToIsoDate(y, "constrain", n), S = this.isoToCalendarDate(T, n);
							if (r = T.year, a = T.month, o = T.day, S.monthCode === m && S.day === h) return {
								month: a,
								day: o,
								year: r
							};
							if ("constrain" === t) {
								var I = this.maxLengthOfMonthCodeInAnyYear(S.monthCode);
								if (S.monthCode === m && S.day === I && h > I) return {
									month: a,
									day: o,
									year: r
								};
								(void 0 === i || S.monthCode === i.monthCode && S.day > i.day) && (i = S, u = T);
							}
						}
						if ("constrain" === t && void 0 !== u) return u;
						throw new RangeError("No recent ".concat(this.id, " year with monthCode ").concat(m, " and day ").concat(h));
					}
				},
				{
					key: "getFirstDayOfWeek",
					value: function getFirstDayOfWeek() {}
				},
				{
					key: "getMinimalDaysInFirstWeek",
					value: function getMinimalDaysInFirstWeek() {}
				}
			]), HelperBase;
		}(), nt = function(e) {
			_inherits(HebrewHelper, e);
			var t = _createSuper(HebrewHelper);
			function HebrewHelper() {
				var e;
				return _classCallCheck(this, HebrewHelper), (e = t.apply(this, arguments)).id = "hebrew", e.calendarType = "lunisolar", e.months = {
					Tishri: {
						leap: 1,
						regular: 1,
						monthCode: "M01",
						days: 30
					},
					Heshvan: {
						leap: 2,
						regular: 2,
						monthCode: "M02",
						days: {
							min: 29,
							max: 30
						}
					},
					Kislev: {
						leap: 3,
						regular: 3,
						monthCode: "M03",
						days: {
							min: 29,
							max: 30
						}
					},
					Tevet: {
						leap: 4,
						regular: 4,
						monthCode: "M04",
						days: 29
					},
					Shevat: {
						leap: 5,
						regular: 5,
						monthCode: "M05",
						days: 30
					},
					Adar: {
						leap: void 0,
						regular: 6,
						monthCode: "M06",
						days: 29
					},
					"Adar I": {
						leap: 6,
						regular: void 0,
						monthCode: "M05L",
						days: 30
					},
					"Adar II": {
						leap: 7,
						regular: void 0,
						monthCode: "M06",
						days: 29
					},
					Nisan: {
						leap: 8,
						regular: 7,
						monthCode: "M07",
						days: 30
					},
					Iyar: {
						leap: 9,
						regular: 8,
						monthCode: "M08",
						days: 29
					},
					Sivan: {
						leap: 10,
						regular: 9,
						monthCode: "M09",
						days: 30
					},
					Tamuz: {
						leap: 11,
						regular: 10,
						monthCode: "M10",
						days: 29
					},
					Av: {
						leap: 12,
						regular: 11,
						monthCode: "M11",
						days: 30
					},
					Elul: {
						leap: 13,
						regular: 12,
						monthCode: "M12",
						days: 29
					}
				}, e;
			}
			return _createClass(HebrewHelper, [
				{
					key: "inLeapYear",
					value: function inLeapYear(e) {
						return (7 * e.year + 1) % 19 < 7;
					}
				},
				{
					key: "monthsInYear",
					value: function monthsInYear(e) {
						return this.inLeapYear(e) ? 13 : 12;
					}
				},
				{
					key: "minimumMonthLength",
					value: function minimumMonthLength(e) {
						return this.minMaxMonthLength(e, "min");
					}
				},
				{
					key: "maximumMonthLength",
					value: function maximumMonthLength(e) {
						return this.minMaxMonthLength(e, "max");
					}
				},
				{
					key: "minMaxMonthLength",
					value: function minMaxMonthLength(e, t) {
						var n = e.month, r = e.year, a = this.getMonthCode(r, n), o = Object.entries(this.months).find((function(e) {
							return e[1].monthCode === a;
						}));
						if (void 0 === o) throw new RangeError("unmatched Hebrew month: ".concat(n));
						var i = o[1].days;
						return "number" == typeof i ? i : i[t];
					}
				},
				{
					key: "maxLengthOfMonthCodeInAnyYear",
					value: function maxLengthOfMonthCodeInAnyYear(e) {
						return [
							"M04",
							"M06",
							"M08",
							"M10",
							"M12"
						].includes(e) ? 29 : 30;
					}
				},
				{
					key: "estimateIsoDate",
					value: function estimateIsoDate(e) {
						return {
							year: e.year - 3760,
							month: 1,
							day: 1
						};
					}
				},
				{
					key: "getMonthCode",
					value: function getMonthCode(e, t) {
						return this.inLeapYear({ year: e }) ? 6 === t ? buildMonthCode(5, !0) : buildMonthCode(t < 6 ? t : t - 1) : buildMonthCode(t);
					}
				},
				{
					key: "adjustCalendarDate",
					value: function adjustCalendarDate(e, t) {
						var n = arguments.length > 2 && void 0 !== arguments[2] ? arguments[2] : "constrain", r = arguments.length > 3 && void 0 !== arguments[3] && arguments[3], a = e.year, o = e.month, i = e.monthCode, u = e.day, s = e.monthExtra;
						if (void 0 === a) throw new TypeError("Missing property: year");
						if (r) {
							if (s) {
								var l = this.months[s];
								if (!l) throw new RangeError("Unrecognized month from formatToParts: ".concat(s));
								o = this.inLeapYear({ year: a }) ? l.leap : l.regular;
							}
							return {
								year: a,
								month: o,
								day: u,
								monthCode: i = this.getMonthCode(a, o)
							};
						}
						if (this.validateCalendarDate(e), void 0 === o) if (i.endsWith("L")) {
							if ("M05L" !== i) throw new RangeError("Hebrew leap month must have monthCode M05L, not ".concat(i));
							if (o = 6, !this.inLeapYear({ year: a })) {
								if ("reject" === n) throw new RangeError("Hebrew monthCode M05L is invalid in year ".concat(a, " which is not a leap year"));
								o = 6, i = "M06";
							}
						} else {
							o = nonLeapMonthCodeNumberPart(i), this.inLeapYear({ year: a }) && o >= 6 && o++;
							var c = this.monthsInYear({ year: a });
							if (o < 1 || o > c) throw new RangeError("Invalid monthCode: ".concat(i));
						}
						else if ("reject" === n ? (RejectToRange(o, 1, this.monthsInYear({ year: a })), RejectToRange(u, 1, this.maximumMonthLength({
							year: a,
							month: o
						}))) : (o = ConstrainToRange(o, 1, this.monthsInYear({ year: a })), u = ConstrainToRange(u, 1, this.maximumMonthLength({
							year: a,
							month: o
						}))), void 0 === i) i = this.getMonthCode(a, o);
						else if (this.getMonthCode(a, o) !== i) throw new RangeError("monthCode ".concat(i, " doesn't correspond to month ").concat(o, " in Hebrew year ").concat(a));
						return _objectSpread2(_objectSpread2({}, e), {}, {
							day: u,
							month: o,
							monthCode: i,
							year: a
						});
					}
				}
			]), HebrewHelper;
		}(tt), rt = function(e) {
			_inherits(IslamicBaseHelper, e);
			var t = _createSuper(IslamicBaseHelper);
			function IslamicBaseHelper() {
				var e;
				return _classCallCheck(this, IslamicBaseHelper), (e = t.apply(this, arguments)).calendarType = "lunar", e.DAYS_PER_ISLAMIC_YEAR = 354 + 11 / 30, e.DAYS_PER_ISO_YEAR = 365.2425, e;
			}
			return _createClass(IslamicBaseHelper, [
				{
					key: "inLeapYear",
					value: function inLeapYear(e, t) {
						var n = {
							year: e.year,
							month: 1,
							monthCode: "M01",
							day: 1
						}, r = {
							year: e.year + 1,
							month: 1,
							monthCode: "M01",
							day: 1
						};
						return 355 === this.calendarDaysUntil(n, r, t);
					}
				},
				{
					key: "monthsInYear",
					value: function monthsInYear() {
						return 12;
					}
				},
				{
					key: "minimumMonthLength",
					value: function minimumMonthLength() {
						return 29;
					}
				},
				{
					key: "maximumMonthLength",
					value: function maximumMonthLength() {
						return 30;
					}
				},
				{
					key: "maxLengthOfMonthCodeInAnyYear",
					value: function maxLengthOfMonthCodeInAnyYear() {
						return 30;
					}
				},
				{
					key: "estimateIsoDate",
					value: function estimateIsoDate(e) {
						var t = this.adjustCalendarDate(e).year;
						return {
							year: Math.floor(t * this.DAYS_PER_ISLAMIC_YEAR / this.DAYS_PER_ISO_YEAR) + 622,
							month: 1,
							day: 1
						};
					}
				}
			]), IslamicBaseHelper;
		}(tt), at = function(e) {
			_inherits(IslamicHelper, e);
			var t = _createSuper(IslamicHelper);
			function IslamicHelper() {
				var e;
				return _classCallCheck(this, IslamicHelper), (e = t.apply(this, arguments)).id = "islamic", e;
			}
			return _createClass(IslamicHelper);
		}(rt), ot = function(e) {
			_inherits(IslamicUmalquraHelper, e);
			var t = _createSuper(IslamicUmalquraHelper);
			function IslamicUmalquraHelper() {
				var e;
				return _classCallCheck(this, IslamicUmalquraHelper), (e = t.apply(this, arguments)).id = "islamic-umalqura", e;
			}
			return _createClass(IslamicUmalquraHelper);
		}(rt), it = function(e) {
			_inherits(IslamicTblaHelper, e);
			var t = _createSuper(IslamicTblaHelper);
			function IslamicTblaHelper() {
				var e;
				return _classCallCheck(this, IslamicTblaHelper), (e = t.apply(this, arguments)).id = "islamic-tbla", e;
			}
			return _createClass(IslamicTblaHelper);
		}(rt), ut = function(e) {
			_inherits(IslamicCivilHelper, e);
			var t = _createSuper(IslamicCivilHelper);
			function IslamicCivilHelper() {
				var e;
				return _classCallCheck(this, IslamicCivilHelper), (e = t.apply(this, arguments)).id = "islamic-civil", e;
			}
			return _createClass(IslamicCivilHelper);
		}(rt), st = function(e) {
			_inherits(IslamicRgsaHelper, e);
			var t = _createSuper(IslamicRgsaHelper);
			function IslamicRgsaHelper() {
				var e;
				return _classCallCheck(this, IslamicRgsaHelper), (e = t.apply(this, arguments)).id = "islamic-rgsa", e;
			}
			return _createClass(IslamicRgsaHelper);
		}(rt), lt = function(e) {
			_inherits(IslamicCcHelper, e);
			var t = _createSuper(IslamicCcHelper);
			function IslamicCcHelper() {
				var e;
				return _classCallCheck(this, IslamicCcHelper), (e = t.apply(this, arguments)).id = "islamicc", e;
			}
			return _createClass(IslamicCcHelper);
		}(rt), ct = function(e) {
			_inherits(PersianHelper, e);
			var t = _createSuper(PersianHelper);
			function PersianHelper() {
				var e;
				return _classCallCheck(this, PersianHelper), (e = t.apply(this, arguments)).id = "persian", e.calendarType = "solar", e;
			}
			return _createClass(PersianHelper, [
				{
					key: "inLeapYear",
					value: function inLeapYear(e, t) {
						return 30 === this.daysInMonth({
							year: e.year,
							month: 12,
							day: 1
						}, t);
					}
				},
				{
					key: "monthsInYear",
					value: function monthsInYear() {
						return 12;
					}
				},
				{
					key: "minimumMonthLength",
					value: function minimumMonthLength(e) {
						var t = e.month;
						return 12 === t ? 29 : t <= 6 ? 31 : 30;
					}
				},
				{
					key: "maximumMonthLength",
					value: function maximumMonthLength(e) {
						var t = e.month;
						return 12 === t ? 30 : t <= 6 ? 31 : 30;
					}
				},
				{
					key: "maxLengthOfMonthCodeInAnyYear",
					value: function maxLengthOfMonthCodeInAnyYear(e) {
						return nonLeapMonthCodeNumberPart(e) <= 6 ? 31 : 30;
					}
				},
				{
					key: "estimateIsoDate",
					value: function estimateIsoDate(e) {
						return {
							year: this.adjustCalendarDate(e).year + 621,
							month: 1,
							day: 1
						};
					}
				}
			]), PersianHelper;
		}(tt), dt = function(e) {
			_inherits(IndianHelper, e);
			var t = _createSuper(IndianHelper);
			function IndianHelper() {
				var e;
				return _classCallCheck(this, IndianHelper), (e = t.apply(this, arguments)).id = "indian", e.calendarType = "solar", e.months = {
					1: {
						length: 30,
						month: 3,
						day: 22,
						leap: {
							length: 31,
							month: 3,
							day: 21
						}
					},
					2: {
						length: 31,
						month: 4,
						day: 21
					},
					3: {
						length: 31,
						month: 5,
						day: 22
					},
					4: {
						length: 31,
						month: 6,
						day: 22
					},
					5: {
						length: 31,
						month: 7,
						day: 23
					},
					6: {
						length: 31,
						month: 8,
						day: 23
					},
					7: {
						length: 30,
						month: 9,
						day: 23
					},
					8: {
						length: 30,
						month: 10,
						day: 23
					},
					9: {
						length: 30,
						month: 11,
						day: 22
					},
					10: {
						length: 30,
						month: 12,
						day: 22
					},
					11: {
						length: 30,
						month: 1,
						nextYear: !0,
						day: 21
					},
					12: {
						length: 30,
						month: 2,
						nextYear: !0,
						day: 20
					}
				}, e.vulnerableToBceBug = "10/11/-79 Saka" !== (/* @__PURE__ */ new Date("0000-01-01T00:00Z")).toLocaleDateString("en-US-u-ca-indian", { timeZone: "UTC" }), e;
			}
			return _createClass(IndianHelper, [
				{
					key: "inLeapYear",
					value: function inLeapYear(e) {
						return isGregorianLeapYear(e.year + 78);
					}
				},
				{
					key: "monthsInYear",
					value: function monthsInYear() {
						return 12;
					}
				},
				{
					key: "minimumMonthLength",
					value: function minimumMonthLength(e) {
						return this.getMonthInfo(e).length;
					}
				},
				{
					key: "maximumMonthLength",
					value: function maximumMonthLength(e) {
						return this.getMonthInfo(e).length;
					}
				},
				{
					key: "maxLengthOfMonthCodeInAnyYear",
					value: function maxLengthOfMonthCodeInAnyYear(e) {
						var t, n = nonLeapMonthCodeNumberPart(e), r = this.months[n];
						return (r = null !== (t = r.leap) && void 0 !== t ? t : r).length;
					}
				},
				{
					key: "getMonthInfo",
					value: function getMonthInfo(e) {
						var t = e.month, n = this.months[t];
						if (void 0 === n) throw new RangeError("Invalid month: ".concat(t));
						return this.inLeapYear(e) && n.leap && (n = n.leap), n;
					}
				},
				{
					key: "estimateIsoDate",
					value: function estimateIsoDate(e) {
						var t = this.adjustCalendarDate(e), n = this.getMonthInfo(t);
						return BalanceISODate(t.year + 78 + (n.nextYear ? 1 : 0), n.month, n.day + t.day - 1);
					}
				},
				{
					key: "checkIcuBugs",
					value: function checkIcuBugs(e) {
						if (this.vulnerableToBceBug && e.year < 1) throw new RangeError("calendar '".concat(this.id, "' is broken for ISO dates before 0001-01-01") + " (see https://bugs.chromium.org/p/v8/issues/detail?id=10529)");
					}
				}
			]), IndianHelper;
		}(tt);
		function isGregorianLeapYear(e) {
			return e % 4 == 0 && (e % 100 != 0 || e % 400 == 0);
		}
		for (var mt, ht, ft, pt = function(e) {
			_inherits(GregorianBaseHelperFixedEpoch, e);
			var t = _createSuper(GregorianBaseHelperFixedEpoch);
			function GregorianBaseHelperFixedEpoch(e, n) {
				var r;
				return _classCallCheck(this, GregorianBaseHelperFixedEpoch), (r = t.call(this)).calendarType = "solar", r.id = e, r.isoEpoch = n, r;
			}
			return _createClass(GregorianBaseHelperFixedEpoch, [
				{
					key: "inLeapYear",
					value: function inLeapYear(e) {
						return isGregorianLeapYear(this.estimateIsoDate({
							month: 1,
							day: 1,
							year: e.year
						}).year);
					}
				},
				{
					key: "monthsInYear",
					value: function monthsInYear() {
						return 12;
					}
				},
				{
					key: "minimumMonthLength",
					value: function minimumMonthLength(e) {
						var t = e.month;
						return 2 === t ? this.inLeapYear(e) ? 29 : 28 : [
							4,
							6,
							9,
							11
						].indexOf(t) >= 0 ? 30 : 31;
					}
				},
				{
					key: "maximumMonthLength",
					value: function maximumMonthLength(e) {
						return this.minimumMonthLength(e);
					}
				},
				{
					key: "maxLengthOfMonthCodeInAnyYear",
					value: function maxLengthOfMonthCodeInAnyYear(e) {
						return [
							31,
							29,
							31,
							30,
							31,
							30,
							31,
							31,
							30,
							31,
							30,
							31
						][nonLeapMonthCodeNumberPart(e) - 1];
					}
				},
				{
					key: "estimateIsoDate",
					value: function estimateIsoDate(e) {
						var t = this.adjustCalendarDate(e);
						return RegulateISODate(t.year + this.isoEpoch.year, t.month + this.isoEpoch.month, t.day + this.isoEpoch.day, "constrain");
					}
				}
			]), GregorianBaseHelperFixedEpoch;
		}(tt), vt = function(e) {
			_inherits(GregorianBaseHelper, e);
			var t = _createSuper(GregorianBaseHelper);
			function GregorianBaseHelper(e, n) {
				var r;
				_classCallCheck(this, GregorianBaseHelper), (r = t.call(this)).hasEra = !0, r.calendarType = "solar", r.id = e;
				var a = function adjustEras(e) {
					var t, n = e;
					if (0 === n.length) throw new RangeError("Invalid era data: eras are required");
					if (1 === n.length && n[0].reverseOf) throw new RangeError("Invalid era data: anchor era cannot count years backwards");
					if (1 === n.length && !n[0].code) throw new RangeError("Invalid era data: at least one named era is required");
					if (n.filter((function(e) {
						return null != e.reverseOf;
					})).length > 1) throw new RangeError("Invalid era data: only one era can count years backwards");
					n.forEach((function(e) {
						if (e.isAnchor || !e.anchorEpoch && !e.reverseOf) {
							if (t) throw new RangeError("Invalid era data: cannot have multiple anchor eras");
							t = e, e.anchorEpoch = { year: e.hasYearZero ? 0 : 1 };
						} else if (!e.code) throw new RangeError("If era name is blank, it must be the anchor era");
					})), (n = n.filter((function(e) {
						return e.code;
					}))).forEach((function(e) {
						var t = e.reverseOf;
						if (t) {
							var r = n.find((function(e) {
								return e.code === t;
							}));
							if (void 0 === r) throw new RangeError("Invalid era data: unmatched reverseOf era: ".concat(t));
							e.reverseOf = r, e.anchorEpoch = r.anchorEpoch, e.isoEpoch = r.isoEpoch;
						}
						void 0 === e.anchorEpoch.month && (e.anchorEpoch.month = 1), void 0 === e.anchorEpoch.day && (e.anchorEpoch.day = 1);
					})), n.sort((function(e, t) {
						if (e.reverseOf) return 1;
						if (t.reverseOf) return -1;
						if (!e.isoEpoch || !t.isoEpoch) throw new RangeError("Invalid era data: missing ISO epoch");
						return t.isoEpoch.year - e.isoEpoch.year;
					}));
					var r = n[n.length - 1].reverseOf;
					if (r && r !== n[n.length - 2]) throw new RangeError("Invalid era data: invalid reverse-sign era");
					return n.forEach((function(e, t) {
						e.genericName = "era".concat(n.length - 1 - t);
					})), {
						eras: n,
						anchorEra: t || n[0]
					};
				}(n), o = a.eras, i = a.anchorEra;
				return r.anchorEra = i, r.eras = o, r;
			}
			return _createClass(GregorianBaseHelper, [
				{
					key: "inLeapYear",
					value: function inLeapYear(e) {
						return isGregorianLeapYear(this.estimateIsoDate({
							month: 1,
							day: 1,
							year: e.year
						}).year);
					}
				},
				{
					key: "monthsInYear",
					value: function monthsInYear() {
						return 12;
					}
				},
				{
					key: "minimumMonthLength",
					value: function minimumMonthLength(e) {
						var t = e.month;
						return 2 === t ? this.inLeapYear(e) ? 29 : 28 : [
							4,
							6,
							9,
							11
						].indexOf(t) >= 0 ? 30 : 31;
					}
				},
				{
					key: "maximumMonthLength",
					value: function maximumMonthLength(e) {
						return this.minimumMonthLength(e);
					}
				},
				{
					key: "maxLengthOfMonthCodeInAnyYear",
					value: function maxLengthOfMonthCodeInAnyYear(e) {
						return [
							31,
							29,
							31,
							30,
							31,
							30,
							31,
							31,
							30,
							31,
							30,
							31
						][nonLeapMonthCodeNumberPart(e) - 1];
					}
				},
				{
					key: "completeEraYear",
					value: function completeEraYear(e) {
						var t = this, n = function checkField(t, n, r) {
							var a = e[t];
							if (null != a && a != n && !(r || []).includes(a)) {
								var o = null == r ? void 0 : r[0], i = o ? "".concat(n, " (also called ").concat(o, ")") : n;
								throw new RangeError("Input ".concat(t, " ").concat(a, " doesn't match calculated value ").concat(i));
							}
						}, r = function eraFromYear(n) {
							var r, a = _objectSpread2(_objectSpread2({}, e), {}, { year: n }), o = t.eras.find((function(e, o) {
								if (o === t.eras.length - 1) {
									if (e.reverseOf) {
										if (n > 0) throw new RangeError("Signed year ".concat(n, " is invalid for era ").concat(e.code));
										return r = e.anchorEpoch.year - n, !0;
									}
									return r = n - e.anchorEpoch.year + (e.hasYearZero ? 0 : 1), !0;
								}
								return t.compareCalendarDates(a, e.anchorEpoch) >= 0 && (r = n - e.anchorEpoch.year + (e.hasYearZero ? 0 : 1), !0);
							}));
							if (!o) throw new RangeError("Year ".concat(n, " was not matched by any era"));
							return {
								eraYear: r,
								era: o.code,
								eraNames: o.names
							};
						}, a = e.year, o = e.eraYear, i = e.era;
						if (null != a) {
							var u = r(a);
							o = u.eraYear, n("era", i = u.era, null == u ? void 0 : u.eraNames), n("eraYear", o);
						} else {
							if (null == o) throw new RangeError("Either year or eraYear and era are required");
							if (void 0 === i) throw new RangeError("era and eraYear must be provided together");
							var s = this.eras.find((function(e) {
								var t = e.code, n = e.names;
								return t === i || (void 0 === n ? [] : n).includes(i);
							}));
							if (!s) throw new RangeError("Era ".concat(i, " (ISO year ").concat(o, ") was not matched by any era"));
							n("year", a = s.reverseOf ? s.anchorEpoch.year - o : o + s.anchorEpoch.year - (s.hasYearZero ? 0 : 1));
							var l = r(a);
							o = l.eraYear, i = l.era;
						}
						return _objectSpread2(_objectSpread2({}, e), {}, {
							year: a,
							eraYear: o,
							era: i
						});
					}
				},
				{
					key: "adjustCalendarDate",
					value: function adjustCalendarDate(e, t) {
						var n = arguments.length > 2 && void 0 !== arguments[2] ? arguments[2] : "constrain", r = e, a = r, o = a.month, i = a.monthCode;
						return void 0 === o && (r = _objectSpread2(_objectSpread2({}, r), {}, { month: nonLeapMonthCodeNumberPart(i) })), this.validateCalendarDate(r), r = this.completeEraYear(r), _get(_getPrototypeOf(GregorianBaseHelper.prototype), "adjustCalendarDate", this).call(this, r, t, n);
					}
				},
				{
					key: "estimateIsoDate",
					value: function estimateIsoDate(e) {
						var t = this.adjustCalendarDate(e), n = t.year, r = t.month, a = t.day, o = this.anchorEra;
						return RegulateISODate(n + o.isoEpoch.year - (o.hasYearZero ? 0 : 1), r, a, "constrain");
					}
				}
			]), GregorianBaseHelper;
		}(tt), Dt = function(e) {
			_inherits(SameMonthDayAsGregorianBaseHelper, e);
			var t = _createSuper(SameMonthDayAsGregorianBaseHelper);
			function SameMonthDayAsGregorianBaseHelper(e, n) {
				return _classCallCheck(this, SameMonthDayAsGregorianBaseHelper), t.call(this, e, n);
			}
			return _createClass(SameMonthDayAsGregorianBaseHelper, [{
				key: "isoToCalendarDate",
				value: function isoToCalendarDate(e) {
					var t = e.year, n = e.month, r = e.day, a = buildMonthCode(n), o = t - this.anchorEra.isoEpoch.year + 1;
					return this.completeEraYear({
						year: o,
						month: n,
						monthCode: a,
						day: r
					});
				}
			}]), SameMonthDayAsGregorianBaseHelper;
		}(vt), gt = function inLeapYear(e) {
			return (e.year + 1) % 4 == 0;
		}, yt = function monthsInYear() {
			return 13;
		}, Tt = function minimumMonthLength(e) {
			return 13 === e.month ? this.inLeapYear(e) ? 6 : 5 : 30;
		}, St = function maximumMonthLength(e) {
			return this.minimumMonthLength(e);
		}, It = function maxLengthOfMonthCodeInAnyYear(e) {
			return "M13" === e ? 6 : 30;
		}, Ct = function(e) {
			_inherits(OrthodoxBaseHelperFixedEpoch, e);
			var t = _createSuper(OrthodoxBaseHelperFixedEpoch);
			function OrthodoxBaseHelperFixedEpoch(e, n) {
				var r;
				return _classCallCheck(this, OrthodoxBaseHelperFixedEpoch), (r = t.call(this, e, n)).inLeapYear = gt, r.monthsInYear = yt, r.minimumMonthLength = Tt, r.maximumMonthLength = St, r.maxLengthOfMonthCodeInAnyYear = It, r;
			}
			return _createClass(OrthodoxBaseHelperFixedEpoch);
		}(pt), _t = function(e) {
			_inherits(OrthodoxBaseHelper, e);
			var t = _createSuper(OrthodoxBaseHelper);
			function OrthodoxBaseHelper(e, n) {
				var r;
				return _classCallCheck(this, OrthodoxBaseHelper), (r = t.call(this, e, n)).inLeapYear = gt, r.monthsInYear = yt, r.minimumMonthLength = Tt, r.maximumMonthLength = St, r.maxLengthOfMonthCodeInAnyYear = It, r;
			}
			return _createClass(OrthodoxBaseHelper);
		}(vt), Ot = function(e) {
			_inherits(EthioaaHelper, e);
			var t = _createSuper(EthioaaHelper);
			function EthioaaHelper() {
				return _classCallCheck(this, EthioaaHelper), t.call(this, "ethioaa", {
					year: -5492,
					month: 7,
					day: 17
				});
			}
			return _createClass(EthioaaHelper);
		}(Ct), bt = function(e) {
			_inherits(CopticHelper, e);
			var t = _createSuper(CopticHelper);
			function CopticHelper() {
				return _classCallCheck(this, CopticHelper), t.call(this, "coptic", [{
					code: "coptic",
					isoEpoch: {
						year: 284,
						month: 8,
						day: 29
					}
				}, {
					code: "coptic-inverse",
					reverseOf: "coptic"
				}]);
			}
			return _createClass(CopticHelper);
		}(_t), wt = function(e) {
			_inherits(EthiopicHelper, e);
			var t = _createSuper(EthiopicHelper);
			function EthiopicHelper() {
				return _classCallCheck(this, EthiopicHelper), t.call(this, "ethiopic", [{
					code: "ethioaa",
					names: ["ethiopic-amete-alem", "mundi"],
					isoEpoch: {
						year: -5492,
						month: 7,
						day: 17
					}
				}, {
					code: "ethiopic",
					names: ["incar"],
					isoEpoch: {
						year: 8,
						month: 8,
						day: 27
					},
					anchorEpoch: { year: 5501 }
				}]);
			}
			return _createClass(EthiopicHelper);
		}(_t), Ft = function(e) {
			_inherits(RocHelper, e);
			var t = _createSuper(RocHelper);
			function RocHelper() {
				return _classCallCheck(this, RocHelper), t.call(this, "roc", [{
					code: "roc",
					names: ["minguo"],
					isoEpoch: {
						year: 1912,
						month: 1,
						day: 1
					}
				}, {
					code: "roc-inverse",
					names: ["before-roc"],
					reverseOf: "roc"
				}]);
			}
			return _createClass(RocHelper);
		}(Dt), kt = function(e) {
			_inherits(BuddhistHelper, e);
			var t = _createSuper(BuddhistHelper);
			function BuddhistHelper() {
				return _classCallCheck(this, BuddhistHelper), t.call(this, "buddhist", {
					year: -543,
					month: 1,
					day: 1
				});
			}
			return _createClass(BuddhistHelper);
		}(pt), Et = function(e) {
			_inherits(GregoryHelper, e);
			var t = _createSuper(GregoryHelper);
			function GregoryHelper() {
				return _classCallCheck(this, GregoryHelper), t.call(this, "gregory", [{
					code: "gregory",
					names: ["ad", "ce"],
					isoEpoch: {
						year: 1,
						month: 1,
						day: 1
					}
				}, {
					code: "gregory-inverse",
					names: ["be", "bce"],
					reverseOf: "gregory"
				}]);
			}
			return _createClass(GregoryHelper, [
				{
					key: "reviseIntlEra",
					value: function reviseIntlEra(e) {
						var t = e.era;
						return "b" === t && (t = "gregory-inverse"), "a" === t && (t = "gregory"), {
							era: t,
							eraYear: e.eraYear
						};
					}
				},
				{
					key: "getFirstDayOfWeek",
					value: function getFirstDayOfWeek() {
						return 1;
					}
				},
				{
					key: "getMinimalDaysInFirstWeek",
					value: function getMinimalDaysInFirstWeek() {
						return 1;
					}
				}
			]), GregoryHelper;
		}(Dt), Bt = function(e) {
			_inherits(JapaneseHelper, e);
			var t = _createSuper(JapaneseHelper);
			function JapaneseHelper() {
				var e;
				return _classCallCheck(this, JapaneseHelper), (e = t.call(this, "japanese", [
					{
						code: "reiwa",
						isoEpoch: {
							year: 2019,
							month: 5,
							day: 1
						},
						anchorEpoch: {
							year: 2019,
							month: 5,
							day: 1
						}
					},
					{
						code: "heisei",
						isoEpoch: {
							year: 1989,
							month: 1,
							day: 8
						},
						anchorEpoch: {
							year: 1989,
							month: 1,
							day: 8
						}
					},
					{
						code: "showa",
						isoEpoch: {
							year: 1926,
							month: 12,
							day: 25
						},
						anchorEpoch: {
							year: 1926,
							month: 12,
							day: 25
						}
					},
					{
						code: "taisho",
						isoEpoch: {
							year: 1912,
							month: 7,
							day: 30
						},
						anchorEpoch: {
							year: 1912,
							month: 7,
							day: 30
						}
					},
					{
						code: "meiji",
						isoEpoch: {
							year: 1868,
							month: 9,
							day: 8
						},
						anchorEpoch: {
							year: 1868,
							month: 9,
							day: 8
						}
					},
					{
						code: "japanese",
						names: [
							"japanese",
							"gregory",
							"ad",
							"ce"
						],
						isoEpoch: {
							year: 1,
							month: 1,
							day: 1
						}
					},
					{
						code: "japanese-inverse",
						names: [
							"japanese-inverse",
							"gregory-inverse",
							"bc",
							"bce"
						],
						reverseOf: "japanese"
					}
				])).erasBeginMidYear = !0, e;
			}
			return _createClass(JapaneseHelper, [{
				key: "reviseIntlEra",
				value: function reviseIntlEra(e, t) {
					var n = e.era, r = e.eraYear, a = t.year;
					return this.eras.find((function(e) {
						return e.code === n;
					})) ? {
						era: n,
						eraYear: r
					} : a < 1 ? {
						era: "japanese-inverse",
						eraYear: 1 - a
					} : {
						era: "japanese",
						eraYear: a
					};
				}
			}]), JapaneseHelper;
		}(Dt), Rt = function(e) {
			_inherits(ChineseBaseHelper, e);
			var t = _createSuper(ChineseBaseHelper);
			function ChineseBaseHelper() {
				var e;
				return _classCallCheck(this, ChineseBaseHelper), (e = t.apply(this, arguments)).calendarType = "lunisolar", e;
			}
			return _createClass(ChineseBaseHelper, [
				{
					key: "inLeapYear",
					value: function inLeapYear(e, t) {
						var n = this.getMonthList(e.year, t);
						return 13 === Object.entries(n).length;
					}
				},
				{
					key: "monthsInYear",
					value: function monthsInYear(e, t) {
						return this.inLeapYear(e, t) ? 13 : 12;
					}
				},
				{
					key: "minimumMonthLength",
					value: function minimumMonthLength() {
						return 29;
					}
				},
				{
					key: "maximumMonthLength",
					value: function maximumMonthLength() {
						return 30;
					}
				},
				{
					key: "maxLengthOfMonthCodeInAnyYear",
					value: function maxLengthOfMonthCodeInAnyYear(e) {
						return [
							"M01L",
							"M09L",
							"M10L",
							"M11L",
							"M12L"
						].includes(e) ? 29 : 30;
					}
				},
				{
					key: "monthDaySearchStartYear",
					value: function monthDaySearchStartYear(e, t) {
						var n, r = null !== (n = {
							M01L: [1651, 1651],
							M02L: [1947, 1765],
							M03L: [1966, 1955],
							M04L: [1963, 1944],
							M05L: [1971, 1952],
							M06L: [1960, 1941],
							M07L: [1968, 1938],
							M08L: [1957, 1718],
							M09L: [1832, 1832],
							M10L: [1870, 1870],
							M11L: [1814, 1814],
							M12L: [1890, 1890]
						}[e]) && void 0 !== n ? n : [1972, 1972];
						return t < 30 ? r[0] : r[1];
					}
				},
				{
					key: "getMonthList",
					value: function getMonthList(e, t) {
						var n = this;
						if (void 0 === e) throw new TypeError("Missing year");
						var r = JSON.stringify({
							func: "getMonthList",
							calendarYear: e,
							id: this.id
						}), a = t.get(r);
						if (a) return a;
						var o = this.getFormatter(), i = function getCalendarDate(e, t) {
							var r = toUtcIsoDateString({
								isoYear: e,
								isoMonth: 2,
								isoDay: 1
							}), a = new Date(r);
							a.setUTCDate(t + 1);
							var i = o.formatToParts(a), u = i.find((function(e) {
								return "month" === e.type;
							})).value, s = +i.find((function(e) {
								return "day" === e.type;
							})).value, l = i.find((function(e) {
								return "relatedYear" === e.type;
							}));
							if (void 0 === l) throw new RangeError("Intl.DateTimeFormat.formatToParts lacks relatedYear in ".concat(n.id, " calendar. Try Node 14+ or modern browsers."));
							return {
								calendarMonthString: u,
								calendarDay: s,
								calendarYearToVerify: +l.value
							};
						}, u = 17, s = i(e, u), l = s.calendarMonthString, c = s.calendarDay, d = s.calendarYearToVerify;
						if ("1" !== l) {
							var m = i(e, u += 29);
							l = m.calendarMonthString, c = m.calendarDay;
						}
						u -= c - 5;
						var h, f, p = {}, v = 1, D = !1;
						do {
							var g = i(e, u);
							l = g.calendarMonthString, c = g.calendarDay, d = g.calendarYearToVerify, h && (p[f].daysInMonth = h + 30 - c), d !== e ? D = !0 : (p[l] = { monthIndex: v++ }, u += 30), h = c, f = l;
						} while (!D);
						return p[f].daysInMonth = h + 30 - c, t.set(r, p), p;
					}
				},
				{
					key: "estimateIsoDate",
					value: function estimateIsoDate(e) {
						var t = e.year, n = e.month;
						return {
							year: t,
							month: n >= 12 ? 12 : n + 1,
							day: 1
						};
					}
				},
				{
					key: "adjustCalendarDate",
					value: function adjustCalendarDate(e, t) {
						var n = arguments.length > 2 && void 0 !== arguments[2] ? arguments[2] : "constrain", r = arguments.length > 3 && void 0 !== arguments[3] && arguments[3], a = e.year, o = e.month, i = e.monthExtra, u = e.day, s = e.monthCode;
						if (void 0 === a) throw new TypeError("Missing property: year");
						if (r) {
							if (i && "bis" !== i) throw new RangeError("Unexpected leap month suffix: ".concat(i));
							var l = buildMonthCode(o, void 0 !== i), c = "".concat(o).concat(i || ""), d = this.getMonthList(a, t)[c];
							if (void 0 === d) throw new RangeError("Unmatched month ".concat(c, " in Chinese year ").concat(a));
							return {
								year: a,
								month: o = d.monthIndex,
								day: u,
								monthCode: l
							};
						}
						if (this.validateCalendarDate(e), void 0 === o) {
							var m = this.getMonthList(a, t), h = s.replace(/^M|L$/g, (function(e) {
								return "L" === e ? "bis" : "";
							}));
							"0" === h[0] && (h = h.slice(1));
							var f = m[h];
							if (void 0 === (o = f && f.monthIndex) && s.endsWith("L") && "M13L" != s && "constrain" === n) {
								var p = +s.replace(/^M0?|L$/g, "");
								(f = m[p]) && (o = f.monthIndex, s = buildMonthCode(p));
							}
							if (void 0 === o) throw new RangeError("Unmatched month ".concat(s, " in Chinese year ").concat(a));
						} else if (void 0 === s) {
							var v = this.getMonthList(a, t), D = Object.entries(v), g = D.length;
							"reject" === n ? (RejectToRange(o, 1, g), RejectToRange(u, 1, this.maximumMonthLength())) : (o = ConstrainToRange(o, 1, g), u = ConstrainToRange(u, 1, this.maximumMonthLength()));
							var y = D.find((function(e) {
								return e[1].monthIndex === o;
							}));
							if (void 0 === y) throw new RangeError("Invalid month ".concat(o, " in Chinese year ").concat(a));
							s = buildMonthCode(+y[0].replace("bis", ""), -1 !== y[0].indexOf("bis"));
						} else {
							var T = this.getMonthList(a, t), S = s.replace(/^M|L$/g, (function(e) {
								return "L" === e ? "bis" : "";
							}));
							"0" === S[0] && (S = S.slice(1));
							var I = T[S];
							if (!I) throw new RangeError("Unmatched monthCode ".concat(s, " in Chinese year ").concat(a));
							if (o !== I.monthIndex) throw new RangeError("monthCode ".concat(s, " doesn't correspond to month ").concat(o, " in Chinese year ").concat(a));
						}
						return _objectSpread2(_objectSpread2({}, e), {}, {
							year: a,
							month: o,
							monthCode: s,
							day: u
						});
					}
				}
			]), ChineseBaseHelper;
		}(tt), Gt = function(e) {
			_inherits(ChineseHelper, e);
			var t = _createSuper(ChineseHelper);
			function ChineseHelper() {
				var e;
				return _classCallCheck(this, ChineseHelper), (e = t.apply(this, arguments)).id = "chinese", e;
			}
			return _createClass(ChineseHelper);
		}(Rt), Mt = function(e) {
			_inherits(DangiHelper, e);
			var t = _createSuper(DangiHelper);
			function DangiHelper() {
				var e;
				return _classCallCheck(this, DangiHelper), (e = t.apply(this, arguments)).id = "dangi", e;
			}
			return _createClass(DangiHelper);
		}(Rt), At = function() {
			function NonIsoCalendar(e) {
				_classCallCheck(this, NonIsoCalendar), this.helper = e;
			}
			return _createClass(NonIsoCalendar, [
				{
					key: "extraFields",
					value: function extraFields(e) {
						return this.helper.hasEra && e.includes("year") ? ["era", "eraYear"] : [];
					}
				},
				{
					key: "resolveFields",
					value: function resolveFields(e) {
						if ("lunisolar" !== this.helper.calendarType) {
							var t, n = new et();
							resolveNonLunisolarMonth(e, void 0, this.helper.monthsInYear({ year: null !== (t = e.year) && void 0 !== t ? t : 1972 }, n));
						}
					}
				},
				{
					key: "dateToISO",
					value: function dateToISO(e, t) {
						var n = new et(), r = this.helper.calendarToIsoDate(e, t, n);
						return n.setObject(r), r;
					}
				},
				{
					key: "monthDayToISOReferenceDate",
					value: function monthDayToISOReferenceDate(e, t) {
						var n = new et(), r = this.helper.monthDayFromFields(e, t, n);
						return n.setObject(r), r;
					}
				},
				{
					key: "fieldKeysToIgnore",
					value: function fieldKeysToIgnore(e) {
						for (var t = /* @__PURE__ */ new Set(), n = 0; n < e.length; n++) {
							var r = e[n];
							switch (t.add(r), r) {
								case "era":
									t.add("eraYear"), t.add("year");
									break;
								case "eraYear":
									t.add("era"), t.add("year");
									break;
								case "year":
									t.add("era"), t.add("eraYear");
									break;
								case "month":
									t.add("monthCode"), this.helper.erasBeginMidYear && (t.add("era"), t.add("eraYear"));
									break;
								case "monthCode":
									t.add("month"), this.helper.erasBeginMidYear && (t.add("era"), t.add("eraYear"));
									break;
								case "day": this.helper.erasBeginMidYear && (t.add("era"), t.add("eraYear"));
							}
						}
						return arrayFromSet(t);
					}
				},
				{
					key: "dateAdd",
					value: function dateAdd(e, t, n) {
						var r = t.years, a = t.months, o = t.weeks, i = t.days, u = et.getCacheForObject(e), s = this.helper.isoToCalendarDate(e, u), l = this.helper.addCalendar(s, {
							years: r,
							months: a,
							weeks: o,
							days: i
						}, n, u), c = this.helper.calendarToIsoDate(l, "constrain", u);
						return et.getCacheForObject(c) || new et(u).setObject(c), c;
					}
				},
				{
					key: "dateUntil",
					value: function dateUntil(e, t, n) {
						var r = et.getCacheForObject(e), a = et.getCacheForObject(t), o = this.helper.isoToCalendarDate(e, r), i = this.helper.isoToCalendarDate(t, a);
						return this.helper.untilCalendar(o, i, n, r);
					}
				},
				{
					key: "isoToDate",
					value: function isoToDate(e, t) {
						var n = et.getCacheForObject(e), r = this.helper.isoToCalendarDate(e, n);
						if (t.dayOfWeek && (r.dayOfWeek = Qe.iso8601.isoToDate(e, { dayOfWeek: !0 }).dayOfWeek), t.dayOfYear) {
							var a = this.helper.startOfCalendarYear(r);
							r.dayOfYear = this.helper.calendarDaysUntil(a, r, n) + 1;
						}
						if (t.weekOfYear && (r.weekOfYear = calendarDateWeekOfYear(this.helper.id, e)), r.daysInWeek = 7, t.daysInMonth && (r.daysInMonth = this.helper.daysInMonth(r, n)), t.daysInYear) {
							var i = this.helper.startOfCalendarYear(r), u = this.helper.addCalendar(i, { years: 1 }, "constrain", n);
							r.daysInYear = this.helper.calendarDaysUntil(i, u, n);
						}
						return t.monthsInYear && (r.monthsInYear = this.helper.monthsInYear(r, n)), t.inLeapYear && (r.inLeapYear = this.helper.inLeapYear(r, n)), r;
					}
				},
				{
					key: "getFirstDayOfWeek",
					value: function getFirstDayOfWeek() {
						return this.helper.getFirstDayOfWeek();
					}
				},
				{
					key: "getMinimalDaysInFirstWeek",
					value: function getMinimalDaysInFirstWeek() {
						return this.helper.getMinimalDaysInFirstWeek();
					}
				}
			]), NonIsoCalendar;
		}(), Pt = 0, jt = [
			nt,
			ct,
			wt,
			Ot,
			bt,
			Gt,
			Mt,
			Ft,
			dt,
			kt,
			Et,
			Bt,
			at,
			ot,
			it,
			ut,
			st,
			lt
		]; Pt < jt.length; Pt++) {
			var Nt = new jt[Pt]();
			Qe[Nt.id] = new At(Nt);
		}
		DefineIntrinsic("calendarImpl", (function calendarImpl(e) {
			return Qe[e];
		}));
		var Yt = Intl.DateTimeFormat;
		function getSlotLazy(e, t) {
			var n = GetSlot(e, t);
			return "function" == typeof n && function ResetSlot(e, t, n) {
				var r = V(e);
				if (void 0 === r) throw new TypeError("Missing slots for the given container");
				if (void 0 === r[t]) throw new TypeError("tried to reset ".concat(t, " which was not set"));
				r[t] = n;
			}(e, t, n = new Yt(GetSlot(e, W), n(GetSlot(e, z)))), n;
		}
		function IsPatchedDateTimeFormat(e) {
			return HasSlot(e, Z);
		}
		var Jt = function() {
			function DateTimeFormatImpl() {
				var e = arguments.length > 0 && void 0 !== arguments[0] ? arguments[0] : void 0, t = arguments.length > 1 && void 0 !== arguments[1] ? arguments[1] : void 0;
				_classCallCheck(this, DateTimeFormatImpl), function createDateTimeFormat(e, t, n) {
					var r, a = void 0 !== n;
					if (a) {
						var o = [
							"localeMatcher",
							"calendar",
							"numberingSystem",
							"hour12",
							"hourCycle",
							"timeZone",
							"weekday",
							"era",
							"year",
							"month",
							"day",
							"dayPeriod",
							"hour",
							"minute",
							"second",
							"fractionalSecondDigits",
							"timeZoneName",
							"formatMatcher",
							"dateStyle",
							"timeStyle"
						];
						r = function ToObject(e) {
							if (null == e) throw new TypeError("Expected object not ".concat(e));
							return Object(e);
						}(n);
						for (var i = Object.create(null), u = 0; u < o.length; u++) {
							var s = o[u];
							Object.prototype.hasOwnProperty.call(r, s) && (i[s] = r[s]);
						}
						r = i;
					} else r = Object.create(null);
					var l = new Yt(t, r), c = l.resolvedOptions();
					if (Q(e), a) {
						var d = Object.assign(Object.create(null), c);
						for (var m in d) Object.prototype.hasOwnProperty.call(r, m) || delete d[m];
						d.hour12 = r.hour12, d.hourCycle = r.hourCycle, SetSlot(e, z, d);
					} else SetSlot(e, z, r);
					SetSlot(e, W, c.locale), SetSlot(e, Z, l), SetSlot(e, U, c.timeZone), SetSlot(e, H, c.calendar), SetSlot(e, P, dateAmend), SetSlot(e, j, yearMonthAmend), SetSlot(e, N, monthDayAmend), SetSlot(e, Y, timeAmend), SetSlot(e, J, datetimeAmend), SetSlot(e, L, instantAmend);
					var h = a ? r.timeZone : void 0;
					if (void 0 === h) SetSlot(e, x, c.timeZone);
					else {
						var f = ToString(h);
						if (f.startsWith("−")) throw new RangeError("Unicode minus (U+2212) is not supported in time zone offsets");
						SetSlot(e, x, ToTemporalTimeZoneIdentifier(f));
					}
				}(this, e, t);
			}
			return _createClass(DateTimeFormatImpl, [
				{
					key: "format",
					get: function get() {
						CheckReceiver(this, IsPatchedDateTimeFormat);
						var e = format.bind(this);
						return Object.defineProperties(e, {
							length: {
								value: 1,
								enumerable: !1,
								writable: !1,
								configurable: !0
							},
							name: {
								value: "",
								enumerable: !1,
								writable: !1,
								configurable: !0
							}
						}), e;
					}
				},
				{
					key: "formatRange",
					value: function formatRange(e, t) {
						return CheckReceiver(this, IsPatchedDateTimeFormat), _formatRange.call(this, e, t);
					}
				},
				{
					key: "formatToParts",
					value: function formatToParts(e) {
						CheckReceiver(this, IsPatchedDateTimeFormat);
						for (var t = arguments.length, n = new Array(t > 1 ? t - 1 : 0), r = 1; r < t; r++) n[r - 1] = arguments[r];
						return _formatToParts.call.apply(_formatToParts, [this, e].concat(n));
					}
				},
				{
					key: "formatRangeToParts",
					value: function formatRangeToParts(e, t) {
						return CheckReceiver(this, IsPatchedDateTimeFormat), _formatRangeToParts.call(this, e, t);
					}
				},
				{
					key: "resolvedOptions",
					value: function resolvedOptions() {
						return CheckReceiver(this, IsPatchedDateTimeFormat), _resolvedOptions.call(this);
					}
				}
			]), DateTimeFormatImpl;
		}();
		"formatToParts" in Yt.prototype || delete Jt.prototype.formatToParts, "formatRangeToParts" in Yt.prototype || delete Jt.prototype.formatRangeToParts;
		var Lt = function DateTimeFormat() {
			return new Jt(arguments.length > 0 && void 0 !== arguments[0] ? arguments[0] : void 0, arguments.length > 1 && void 0 !== arguments[1] ? arguments[1] : void 0);
		};
		function _resolvedOptions() {
			var e = GetSlot(this, Z).resolvedOptions();
			return e.timeZone = GetSlot(this, x), e;
		}
		function format(e) {
			var t, n, r, a = extractOverrides(e, this);
			if (a.formatter) n = a.formatter, r = [epochNsToMs(a.epochNs, "floor")];
			else {
				n = GetSlot(this, Z);
				for (var o = arguments.length, i = new Array(o > 1 ? o - 1 : 0), u = 1; u < o; u++) i[u - 1] = arguments[u];
				r = [e].concat(i);
			}
			return (t = n).format.apply(t, _toConsumableArray(r));
		}
		function _formatToParts(e) {
			var t, n, r, a = extractOverrides(e, this);
			if (a.formatter) n = a.formatter, r = [epochNsToMs(a.epochNs, "floor")];
			else {
				n = GetSlot(this, Z);
				for (var o = arguments.length, i = new Array(o > 1 ? o - 1 : 0), u = 1; u < o; u++) i[u - 1] = arguments[u];
				r = [e].concat(i);
			}
			return (t = n).formatToParts.apply(t, _toConsumableArray(r));
		}
		function _formatRange(e, t) {
			var n;
			if (void 0 === e || void 0 === t) throw new TypeError("Intl.DateTimeFormat.formatRange requires two values");
			var r, a = toDateTimeFormattable(e), o = toDateTimeFormattable(t), i = [a, o];
			if (isTemporalObject(a) !== isTemporalObject(o)) throw new TypeError("Intl.DateTimeFormat.formatRange accepts two values of the same type");
			if (isTemporalObject(a)) {
				if (!sameTemporalType(a, o)) throw new TypeError("Intl.DateTimeFormat.formatRange accepts two values of the same type");
				var u = extractOverrides(a, this), s = u.epochNs, l = u.formatter, c = extractOverrides(o, this), d = c.epochNs;
				c.formatter, l && (r = l, i = [epochNsToMs(s, "floor"), epochNsToMs(d, "floor")]);
			}
			return r || (r = GetSlot(this, Z)), (n = r).formatRange.apply(n, _toConsumableArray(i));
		}
		function _formatRangeToParts(e, t) {
			var n;
			if (void 0 === e || void 0 === t) throw new TypeError("Intl.DateTimeFormat.formatRange requires two values");
			var r, a = toDateTimeFormattable(e), o = toDateTimeFormattable(t), i = [a, o];
			if (isTemporalObject(a) !== isTemporalObject(o)) throw new TypeError("Intl.DateTimeFormat.formatRangeToParts accepts two values of the same type");
			if (isTemporalObject(a)) {
				if (!sameTemporalType(a, o)) throw new TypeError("Intl.DateTimeFormat.formatRangeToParts accepts two values of the same type");
				var u = extractOverrides(a, this), s = u.epochNs, l = u.formatter, c = extractOverrides(o, this), d = c.epochNs;
				c.formatter, l && (r = l, i = [epochNsToMs(s, "floor"), epochNsToMs(d, "floor")]);
			}
			return r || (r = GetSlot(this, Z)), (n = r).formatRangeToParts.apply(n, _toConsumableArray(i));
		}
		function amend() {
			for (var e = arguments.length > 0 && void 0 !== arguments[0] ? arguments[0] : {}, t = arguments.length > 1 && void 0 !== arguments[1] ? arguments[1] : {}, n = Object.assign({}, e), r = [
				"year",
				"month",
				"day",
				"hour",
				"minute",
				"second",
				"weekday",
				"dayPeriod",
				"timeZoneName",
				"dateStyle",
				"timeStyle"
			], a = 0; a < r.length; a++) {
				var o = r[a];
				n[o] = o in t ? t[o] : n[o], !1 !== n[o] && void 0 !== n[o] || delete n[o];
			}
			return n;
		}
		function timeAmend(e) {
			var t = amend(e, {
				year: !1,
				month: !1,
				day: !1,
				weekday: !1,
				timeZoneName: !1,
				dateStyle: !1
			});
			if ("long" !== t.timeStyle && "full" !== t.timeStyle || (delete t.timeStyle, Object.assign(t, {
				hour: "numeric",
				minute: "2-digit",
				second: "2-digit"
			})), !hasTimeOptions(t)) {
				if (hasAnyDateTimeOptions(e)) throw new TypeError("cannot format Temporal.PlainTime with options [".concat(Object.keys(e), "]"));
				Object.assign(t, {
					hour: "numeric",
					minute: "numeric",
					second: "numeric"
				});
			}
			return t;
		}
		function yearMonthAmend(e) {
			var t = amend(e, {
				day: !1,
				hour: !1,
				minute: !1,
				second: !1,
				weekday: !1,
				dayPeriod: !1,
				timeZoneName: !1,
				timeStyle: !1
			});
			if ("dateStyle" in t && t.dateStyle) {
				var n = t.dateStyle;
				delete t.dateStyle, Object.assign(t, {
					short: {
						year: "2-digit",
						month: "numeric"
					},
					medium: {
						year: "numeric",
						month: "short"
					},
					long: {
						year: "numeric",
						month: "long"
					},
					full: {
						year: "numeric",
						month: "long"
					}
				}[n]);
			}
			if (!("year" in t || "month" in t || "era" in t)) {
				if (hasAnyDateTimeOptions(e)) throw new TypeError("cannot format PlainYearMonth with options [".concat(Object.keys(e), "]"));
				Object.assign(t, {
					year: "numeric",
					month: "numeric"
				});
			}
			return t;
		}
		function monthDayAmend(e) {
			var t = amend(e, {
				year: !1,
				hour: !1,
				minute: !1,
				second: !1,
				weekday: !1,
				dayPeriod: !1,
				timeZoneName: !1,
				timeStyle: !1
			});
			if ("dateStyle" in t && t.dateStyle) {
				var n = t.dateStyle;
				delete t.dateStyle, Object.assign(t, {
					short: {
						month: "numeric",
						day: "numeric"
					},
					medium: {
						month: "short",
						day: "numeric"
					},
					long: {
						month: "long",
						day: "numeric"
					},
					full: {
						month: "long",
						day: "numeric"
					}
				}[n]);
			}
			if (!("month" in t) && !("day" in t)) {
				if (hasAnyDateTimeOptions(e)) throw new TypeError("cannot format PlainMonthDay with options [".concat(Object.keys(e), "]"));
				Object.assign(t, {
					month: "numeric",
					day: "numeric"
				});
			}
			return t;
		}
		function dateAmend(e) {
			var t = amend(e, {
				hour: !1,
				minute: !1,
				second: !1,
				dayPeriod: !1,
				timeZoneName: !1,
				timeStyle: !1
			});
			if (!hasDateOptions(t)) {
				if (hasAnyDateTimeOptions(e)) throw new TypeError("cannot format PlainDate with options [".concat(Object.keys(e), "]"));
				Object.assign(t, {
					year: "numeric",
					month: "numeric",
					day: "numeric"
				});
			}
			return t;
		}
		function datetimeAmend(e) {
			var t = amend(e, { timeZoneName: !1 });
			if ("long" !== t.timeStyle && "full" !== t.timeStyle || (delete t.timeStyle, Object.assign(t, {
				hour: "numeric",
				minute: "2-digit",
				second: "2-digit"
			}), !t.dateStyle) || (Object.assign(t, {
				short: {
					year: "numeric",
					month: "numeric",
					day: "numeric"
				},
				medium: {
					year: "numeric",
					month: "short",
					day: "numeric"
				},
				long: {
					year: "numeric",
					month: "long",
					day: "numeric"
				},
				full: {
					year: "numeric",
					month: "long",
					day: "numeric",
					weekday: "long"
				}
			}[t.dateStyle]), delete t.dateStyle), !hasTimeOptions(t) && !hasDateOptions(t)) {
				if (hasAnyDateTimeOptions(e)) throw new TypeError("cannot format PlainDateTime with options [".concat(Object.keys(e), "]"));
				Object.assign(t, {
					year: "numeric",
					month: "numeric",
					day: "numeric",
					hour: "numeric",
					minute: "numeric",
					second: "numeric"
				});
			}
			return t;
		}
		function instantAmend(e) {
			var t = e;
			return hasTimeOptions(t) || hasDateOptions(t) || (t = Object.assign({}, t, {
				year: "numeric",
				month: "numeric",
				day: "numeric",
				hour: "numeric",
				minute: "numeric",
				second: "numeric"
			})), t;
		}
		function hasDateOptions(e) {
			return "year" in e || "month" in e || "day" in e || "weekday" in e || "dateStyle" in e || "era" in e;
		}
		function hasTimeOptions(e) {
			return "hour" in e || "minute" in e || "second" in e || "timeStyle" in e || "dayPeriod" in e || "fractionalSecondDigits" in e;
		}
		function hasAnyDateTimeOptions(e) {
			return hasDateOptions(e) || hasTimeOptions(e) || "dateStyle" in e || "timeStyle" in e || "timeZoneName" in e;
		}
		function isTemporalObject(e) {
			return IsTemporalDate(e) || IsTemporalTime(e) || IsTemporalDateTime(e) || IsTemporalZonedDateTime(e) || IsTemporalYearMonth(e) || IsTemporalMonthDay(e) || IsTemporalInstant(e);
		}
		function toDateTimeFormattable(e) {
			return isTemporalObject(e) ? e : ToNumber(e);
		}
		function sameTemporalType(e, t) {
			return !(!isTemporalObject(e) || !isTemporalObject(t) || IsTemporalTime(e) && !IsTemporalTime(t) || IsTemporalDate(e) && !IsTemporalDate(t) || IsTemporalDateTime(e) && !IsTemporalDateTime(t) || IsTemporalZonedDateTime(e) && !IsTemporalZonedDateTime(t) || IsTemporalYearMonth(e) && !IsTemporalYearMonth(t) || IsTemporalMonthDay(e) && !IsTemporalMonthDay(t) || IsTemporalInstant(e) && !IsTemporalInstant(t));
		}
		function extractOverrides(e, t) {
			if (IsTemporalTime(e)) {
				var n = {
					isoDate: {
						year: 1970,
						month: 1,
						day: 1
					},
					time: GetSlot(e, y)
				};
				return {
					epochNs: GetEpochNanosecondsFor(GetSlot(t, U), n, "compatible"),
					formatter: getSlotLazy(t, Y)
				};
			}
			if (IsTemporalYearMonth(e)) {
				var r = GetSlot(e, T), a = GetSlot(t, H);
				if (r !== a) throw new RangeError("cannot format PlainYearMonth with calendar ".concat(r, " in locale with calendar ").concat(a));
				var o = CombineISODateAndTimeRecord(GetSlot(e, D), {
					deltaDays: 0,
					hour: 12,
					minute: 0,
					second: 0,
					millisecond: 0,
					microsecond: 0,
					nanosecond: 0
				});
				return {
					epochNs: GetEpochNanosecondsFor(GetSlot(t, U), o, "compatible"),
					formatter: getSlotLazy(t, j)
				};
			}
			if (IsTemporalMonthDay(e)) {
				var i = GetSlot(e, T), u = GetSlot(t, H);
				if (i !== u) throw new RangeError("cannot format PlainMonthDay with calendar ".concat(i, " in locale with calendar ").concat(u));
				var s = CombineISODateAndTimeRecord(GetSlot(e, D), {
					deltaDays: 0,
					hour: 12,
					minute: 0,
					second: 0,
					millisecond: 0,
					microsecond: 0,
					nanosecond: 0
				});
				return {
					epochNs: GetEpochNanosecondsFor(GetSlot(t, U), s, "compatible"),
					formatter: getSlotLazy(t, N)
				};
			}
			if (IsTemporalDate(e)) {
				var l = GetSlot(e, T), c = GetSlot(t, H);
				if ("iso8601" !== l && l !== c) throw new RangeError("cannot format PlainDate with calendar ".concat(l, " in locale with calendar ").concat(c));
				var d = CombineISODateAndTimeRecord(GetSlot(e, D), {
					deltaDays: 0,
					hour: 12,
					minute: 0,
					second: 0,
					millisecond: 0,
					microsecond: 0,
					nanosecond: 0
				});
				return {
					epochNs: GetEpochNanosecondsFor(GetSlot(t, U), d, "compatible"),
					formatter: getSlotLazy(t, P)
				};
			}
			if (IsTemporalDateTime(e)) {
				var m = GetSlot(e, T), h = GetSlot(t, H);
				if ("iso8601" !== m && m !== h) throw new RangeError("cannot format PlainDateTime with calendar ".concat(m, " in locale with calendar ").concat(h));
				var f = GetSlot(e, g);
				return {
					epochNs: GetEpochNanosecondsFor(GetSlot(t, U), f, "compatible"),
					formatter: getSlotLazy(t, J)
				};
			}
			if (IsTemporalZonedDateTime(e)) throw new TypeError("Temporal.ZonedDateTime not supported in DateTimeFormat methods. Use toLocaleString() instead.");
			return IsTemporalInstant(e) ? {
				epochNs: GetSlot(e, v),
				formatter: getSlotLazy(t, L)
			} : {};
		}
		function temporalDurationToCompatibilityRecord(e) {
			var t = Object.create(null);
			return t.years = GetSlot(e, O), t.months = GetSlot(e, b), t.weeks = GetSlot(e, w), t.days = GetSlot(e, k), t.hours = GetSlot(e, E), t.minutes = GetSlot(e, B), t.seconds = GetSlot(e, R), t.milliseconds = GetSlot(e, G), t.microseconds = GetSlot(e, M), t.nanoseconds = GetSlot(e, A), t;
		}
		Jt.prototype.constructor = Lt, Object.defineProperty(Lt, "prototype", {
			value: Jt.prototype,
			writable: !1,
			enumerable: !1,
			configurable: !1
		}), Lt.supportedLocalesOf = Yt.supportedLocalesOf, MakeIntrinsicClass(Lt, "Intl.DateTimeFormat");
		var Zt = null !== (mt = null === (ht = Intl.DurationFormat) || void 0 === ht ? void 0 : ht.prototype) && void 0 !== mt ? mt : Object.create(null), Ut = Zt.format, xt = Zt.formatToParts;
		function ModifiedIntlDurationFormatPrototypeFormat(e) {
			Intl.DurationFormat.prototype.resolvedOptions.call(this);
			var t = temporalDurationToCompatibilityRecord(ToTemporalDuration(e));
			return Ut.call(this, t);
		}
		null !== (ft = Intl.DurationFormat) && void 0 !== ft && ft.prototype && (Intl.DurationFormat.prototype.format = ModifiedIntlDurationFormatPrototypeFormat, Intl.DurationFormat.prototype.formatToParts = function formatToParts(e) {
			Intl.DurationFormat.prototype.resolvedOptions.call(this);
			var t = temporalDurationToCompatibilityRecord(ToTemporalDuration(e));
			return xt.call(this, t);
		});
		var Ht = Object.freeze({
			__proto__: null,
			DateTimeFormat: Lt,
			ModifiedIntlDurationFormatPrototypeFormat
		}), Wt = function() {
			function Instant(e) {
				if (_classCallCheck(this, Instant), arguments.length < 1) throw new TypeError("missing argument: epochNanoseconds is required");
				CreateTemporalInstantSlots(this, ToBigInt(e));
			}
			return _createClass(Instant, [
				{
					key: "epochMilliseconds",
					get: function get() {
						return CheckReceiver(this, IsTemporalInstant), epochNsToMs(GetSlot(this, v), "floor");
					}
				},
				{
					key: "epochNanoseconds",
					get: function get() {
						return CheckReceiver(this, IsTemporalInstant), ToBigIntExternal(t.BigInt(GetSlot(this, v)));
					}
				},
				{
					key: "add",
					value: function add(e) {
						return CheckReceiver(this, IsTemporalInstant), AddDurationToInstant("add", this, e);
					}
				},
				{
					key: "subtract",
					value: function subtract(e) {
						return CheckReceiver(this, IsTemporalInstant), AddDurationToInstant("subtract", this, e);
					}
				},
				{
					key: "until",
					value: function until(e) {
						var t = arguments.length > 1 && void 0 !== arguments[1] ? arguments[1] : void 0;
						return CheckReceiver(this, IsTemporalInstant), DifferenceTemporalInstant("until", this, e, t);
					}
				},
				{
					key: "since",
					value: function since(e) {
						var t = arguments.length > 1 && void 0 !== arguments[1] ? arguments[1] : void 0;
						return CheckReceiver(this, IsTemporalInstant), DifferenceTemporalInstant("since", this, e, t);
					}
				},
				{
					key: "round",
					value: function round(e) {
						if (CheckReceiver(this, IsTemporalInstant), void 0 === e) throw new TypeError("options parameter is required");
						var t = "string" == typeof e ? CreateOnePropObject("smallestUnit", e) : GetOptionsObject(e), n = GetTemporalRoundingIncrementOption(t), r = GetRoundingModeOption(t, "halfExpand"), a = GetTemporalUnitValuedOption(t, "smallestUnit", "time", We);
						return ValidateTemporalRoundingIncrement(n, {
							hour: 24,
							minute: 1440,
							second: 86400,
							millisecond: 864e5,
							microsecond: 864e8,
							nanosecond: 864e11
						}[a], !0), CreateTemporalInstant(RoundTemporalInstant(GetSlot(this, v), n, a, r));
					}
				},
				{
					key: "equals",
					value: function equals(e) {
						CheckReceiver(this, IsTemporalInstant);
						var n = ToTemporalInstant(e), r = GetSlot(this, v), a = GetSlot(n, v);
						return t.equal(t.BigInt(r), t.BigInt(a));
					}
				},
				{
					key: "toString",
					value: function toString() {
						var e = arguments.length > 0 && void 0 !== arguments[0] ? arguments[0] : void 0;
						CheckReceiver(this, IsTemporalInstant);
						var t = GetOptionsObject(e), n = GetTemporalFractionalSecondDigitsOption(t), r = GetRoundingModeOption(t, "trunc"), a = GetTemporalUnitValuedOption(t, "smallestUnit", "time", void 0);
						if ("hour" === a) throw new RangeError("smallestUnit must be a time unit other than \"hour\"");
						var o = t.timeZone;
						void 0 !== o && (o = ToTemporalTimeZoneIdentifier(o));
						var i = ToSecondsStringPrecisionRecord(a, n), u = i.precision, s = i.unit, l = i.increment;
						return TemporalInstantToString(CreateTemporalInstant(RoundTemporalInstant(GetSlot(this, v), l, s, r)), o, u);
					}
				},
				{
					key: "toJSON",
					value: function toJSON() {
						return CheckReceiver(this, IsTemporalInstant), TemporalInstantToString(this, void 0, "auto");
					}
				},
				{
					key: "toLocaleString",
					value: function toLocaleString() {
						var e = arguments.length > 0 && void 0 !== arguments[0] ? arguments[0] : void 0, t = arguments.length > 1 && void 0 !== arguments[1] ? arguments[1] : void 0;
						return CheckReceiver(this, IsTemporalInstant), new Lt(e, t).format(this);
					}
				},
				{
					key: "valueOf",
					value: function valueOf() {
						ValueOfThrows("Instant");
					}
				},
				{
					key: "toZonedDateTimeISO",
					value: function toZonedDateTimeISO(e) {
						CheckReceiver(this, IsTemporalInstant);
						var t = ToTemporalTimeZoneIdentifier(e);
						return CreateTemporalZonedDateTime(GetSlot(this, v), t, "iso8601");
					}
				}
			], [
				{
					key: "fromEpochMilliseconds",
					value: function fromEpochMilliseconds(e) {
						return CreateTemporalInstant(epochMsToNs(ToNumber(e)));
					}
				},
				{
					key: "fromEpochNanoseconds",
					value: function fromEpochNanoseconds(e) {
						return CreateTemporalInstant(ToBigInt(e));
					}
				},
				{
					key: "from",
					value: function from(e) {
						return ToTemporalInstant(e);
					}
				},
				{
					key: "compare",
					value: function compare(e, n) {
						var r = ToTemporalInstant(e), a = ToTemporalInstant(n), o = GetSlot(r, v), i = GetSlot(a, v);
						return t.lessThan(o, i) ? -1 : t.greaterThan(o, i) ? 1 : 0;
					}
				}
			]), Instant;
		}();
		MakeIntrinsicClass(Wt, "Temporal.Instant");
		var zt = function() {
			function PlainDate(e, t, n) {
				var r = arguments.length > 3 && void 0 !== arguments[3] ? arguments[3] : "iso8601";
				_classCallCheck(this, PlainDate);
				var a = ToIntegerWithTruncation(e), o = ToIntegerWithTruncation(t), i = ToIntegerWithTruncation(n), u = CanonicalizeCalendar(void 0 === r ? "iso8601" : RequireString(r));
				RejectISODate(a, o, i), CreateTemporalDateSlots(this, {
					year: a,
					month: o,
					day: i
				}, u);
			}
			return _createClass(PlainDate, [
				{
					key: "calendarId",
					get: function get() {
						return CheckReceiver(this, IsTemporalDate), GetSlot(this, T);
					}
				},
				{
					key: "era",
					get: function get() {
						return getCalendarProperty$4(this, "era");
					}
				},
				{
					key: "eraYear",
					get: function get() {
						return getCalendarProperty$4(this, "eraYear");
					}
				},
				{
					key: "year",
					get: function get() {
						return getCalendarProperty$4(this, "year");
					}
				},
				{
					key: "month",
					get: function get() {
						return getCalendarProperty$4(this, "month");
					}
				},
				{
					key: "monthCode",
					get: function get() {
						return getCalendarProperty$4(this, "monthCode");
					}
				},
				{
					key: "day",
					get: function get() {
						return getCalendarProperty$4(this, "day");
					}
				},
				{
					key: "dayOfWeek",
					get: function get() {
						return getCalendarProperty$4(this, "dayOfWeek");
					}
				},
				{
					key: "dayOfYear",
					get: function get() {
						return getCalendarProperty$4(this, "dayOfYear");
					}
				},
				{
					key: "weekOfYear",
					get: function get() {
						var e;
						return null === (e = getCalendarProperty$4(this, "weekOfYear")) || void 0 === e ? void 0 : e.week;
					}
				},
				{
					key: "yearOfWeek",
					get: function get() {
						var e;
						return null === (e = getCalendarProperty$4(this, "weekOfYear")) || void 0 === e ? void 0 : e.year;
					}
				},
				{
					key: "daysInWeek",
					get: function get() {
						return getCalendarProperty$4(this, "daysInWeek");
					}
				},
				{
					key: "daysInMonth",
					get: function get() {
						return getCalendarProperty$4(this, "daysInMonth");
					}
				},
				{
					key: "daysInYear",
					get: function get() {
						return getCalendarProperty$4(this, "daysInYear");
					}
				},
				{
					key: "monthsInYear",
					get: function get() {
						return getCalendarProperty$4(this, "monthsInYear");
					}
				},
				{
					key: "inLeapYear",
					get: function get() {
						return getCalendarProperty$4(this, "inLeapYear");
					}
				},
				{
					key: "with",
					value: function _with(e) {
						var t = arguments.length > 1 && void 0 !== arguments[1] ? arguments[1] : void 0;
						if (CheckReceiver(this, IsTemporalDate), !IsObject(e)) throw new TypeError("invalid argument");
						RejectTemporalLikeObject(e);
						var n = GetSlot(this, T), r = ISODateToFields(n, GetSlot(this, D));
						return CreateTemporalDate(CalendarDateFromFields(n, r = CalendarMergeFields(n, r, PrepareCalendarFields(n, e, [
							"year",
							"month",
							"monthCode",
							"day"
						], [], "partial")), GetTemporalOverflowOption(GetOptionsObject(t))), n);
					}
				},
				{
					key: "withCalendar",
					value: function withCalendar(e) {
						CheckReceiver(this, IsTemporalDate);
						var t = ToTemporalCalendarIdentifier(e);
						return CreateTemporalDate(GetSlot(this, D), t);
					}
				},
				{
					key: "add",
					value: function add(e) {
						var t = arguments.length > 1 && void 0 !== arguments[1] ? arguments[1] : void 0;
						return CheckReceiver(this, IsTemporalDate), AddDurationToDate("add", this, e, t);
					}
				},
				{
					key: "subtract",
					value: function subtract(e) {
						var t = arguments.length > 1 && void 0 !== arguments[1] ? arguments[1] : void 0;
						return CheckReceiver(this, IsTemporalDate), AddDurationToDate("subtract", this, e, t);
					}
				},
				{
					key: "until",
					value: function until(e) {
						var t = arguments.length > 1 && void 0 !== arguments[1] ? arguments[1] : void 0;
						return CheckReceiver(this, IsTemporalDate), DifferenceTemporalPlainDate("until", this, e, t);
					}
				},
				{
					key: "since",
					value: function since(e) {
						var t = arguments.length > 1 && void 0 !== arguments[1] ? arguments[1] : void 0;
						return CheckReceiver(this, IsTemporalDate), DifferenceTemporalPlainDate("since", this, e, t);
					}
				},
				{
					key: "equals",
					value: function equals(e) {
						CheckReceiver(this, IsTemporalDate);
						var t = ToTemporalDate(e);
						return 0 === CompareISODate(GetSlot(this, D), GetSlot(t, D)) && CalendarEquals(GetSlot(this, T), GetSlot(t, T));
					}
				},
				{
					key: "toString",
					value: function toString() {
						var e = arguments.length > 0 && void 0 !== arguments[0] ? arguments[0] : void 0;
						return CheckReceiver(this, IsTemporalDate), TemporalDateToString(this, GetTemporalShowCalendarNameOption(GetOptionsObject(e)));
					}
				},
				{
					key: "toJSON",
					value: function toJSON() {
						return CheckReceiver(this, IsTemporalDate), TemporalDateToString(this);
					}
				},
				{
					key: "toLocaleString",
					value: function toLocaleString() {
						var e = arguments.length > 0 && void 0 !== arguments[0] ? arguments[0] : void 0, t = arguments.length > 1 && void 0 !== arguments[1] ? arguments[1] : void 0;
						return CheckReceiver(this, IsTemporalDate), new Lt(e, t).format(this);
					}
				},
				{
					key: "valueOf",
					value: function valueOf() {
						ValueOfThrows("PlainDate");
					}
				},
				{
					key: "toPlainDateTime",
					value: function toPlainDateTime() {
						var e = arguments.length > 0 && void 0 !== arguments[0] ? arguments[0] : void 0;
						CheckReceiver(this, IsTemporalDate);
						var t = ToTimeRecordOrMidnight(e);
						return CreateTemporalDateTime(CombineISODateAndTimeRecord(GetSlot(this, D), t), GetSlot(this, T));
					}
				},
				{
					key: "toZonedDateTime",
					value: function toZonedDateTime(e) {
						var t, n;
						if (CheckReceiver(this, IsTemporalDate), IsObject(e)) {
							var r = e.timeZone;
							void 0 === r ? t = ToTemporalTimeZoneIdentifier(e) : (t = ToTemporalTimeZoneIdentifier(r), n = e.plainTime);
						} else t = ToTemporalTimeZoneIdentifier(e);
						var a = GetSlot(this, D);
						return CreateTemporalZonedDateTime(void 0 === n ? GetStartOfDay(t, a) : GetEpochNanosecondsFor(t, CombineISODateAndTimeRecord(a, GetSlot(n = ToTemporalTime(n), y)), "compatible"), t, GetSlot(this, T));
					}
				},
				{
					key: "toPlainYearMonth",
					value: function toPlainYearMonth() {
						CheckReceiver(this, IsTemporalDate);
						var e = GetSlot(this, T);
						return CreateTemporalYearMonth(CalendarYearMonthFromFields(e, ISODateToFields(e, GetSlot(this, D)), "constrain"), e);
					}
				},
				{
					key: "toPlainMonthDay",
					value: function toPlainMonthDay() {
						CheckReceiver(this, IsTemporalDate);
						var e = GetSlot(this, T);
						return CreateTemporalMonthDay(CalendarMonthDayFromFields(e, ISODateToFields(e, GetSlot(this, D)), "constrain"), e);
					}
				}
			], [{
				key: "from",
				value: function from(e) {
					return ToTemporalDate(e, arguments.length > 1 && void 0 !== arguments[1] ? arguments[1] : void 0);
				}
			}, {
				key: "compare",
				value: function compare(e, t) {
					var n = ToTemporalDate(e), r = ToTemporalDate(t);
					return CompareISODate(GetSlot(n, D), GetSlot(r, D));
				}
			}]), PlainDate;
		}();
		function getCalendarProperty$4(e, t) {
			CheckReceiver(e, IsTemporalDate);
			var n = GetSlot(e, D);
			return calendarImplForObj(e).isoToDate(n, _defineProperty({}, t, !0))[t];
		}
		MakeIntrinsicClass(zt, "Temporal.PlainDate");
		var qt = function() {
			function PlainDateTime(e, t, n) {
				var r = arguments.length > 3 && void 0 !== arguments[3] ? arguments[3] : 0, a = arguments.length > 4 && void 0 !== arguments[4] ? arguments[4] : 0, o = arguments.length > 5 && void 0 !== arguments[5] ? arguments[5] : 0, i = arguments.length > 6 && void 0 !== arguments[6] ? arguments[6] : 0, u = arguments.length > 7 && void 0 !== arguments[7] ? arguments[7] : 0, s = arguments.length > 8 && void 0 !== arguments[8] ? arguments[8] : 0, l = arguments.length > 9 && void 0 !== arguments[9] ? arguments[9] : "iso8601";
				_classCallCheck(this, PlainDateTime);
				var c = ToIntegerWithTruncation(e), d = ToIntegerWithTruncation(t), m = ToIntegerWithTruncation(n), h = void 0 === r ? 0 : ToIntegerWithTruncation(r), f = void 0 === a ? 0 : ToIntegerWithTruncation(a), p = void 0 === o ? 0 : ToIntegerWithTruncation(o), v = void 0 === i ? 0 : ToIntegerWithTruncation(i), D = void 0 === u ? 0 : ToIntegerWithTruncation(u), g = void 0 === s ? 0 : ToIntegerWithTruncation(s), y = CanonicalizeCalendar(void 0 === l ? "iso8601" : RequireString(l));
				RejectDateTime(c, d, m, h, f, p, v, D, g), CreateTemporalDateTimeSlots(this, {
					isoDate: {
						year: c,
						month: d,
						day: m
					},
					time: {
						hour: h,
						minute: f,
						second: p,
						millisecond: v,
						microsecond: D,
						nanosecond: g
					}
				}, y);
			}
			return _createClass(PlainDateTime, [
				{
					key: "calendarId",
					get: function get() {
						return CheckReceiver(this, IsTemporalDateTime), GetSlot(this, T);
					}
				},
				{
					key: "year",
					get: function get() {
						return getCalendarProperty$3(this, "year");
					}
				},
				{
					key: "month",
					get: function get() {
						return getCalendarProperty$3(this, "month");
					}
				},
				{
					key: "monthCode",
					get: function get() {
						return getCalendarProperty$3(this, "monthCode");
					}
				},
				{
					key: "day",
					get: function get() {
						return getCalendarProperty$3(this, "day");
					}
				},
				{
					key: "hour",
					get: function get() {
						return getTimeProperty$1(this, "hour");
					}
				},
				{
					key: "minute",
					get: function get() {
						return getTimeProperty$1(this, "minute");
					}
				},
				{
					key: "second",
					get: function get() {
						return getTimeProperty$1(this, "second");
					}
				},
				{
					key: "millisecond",
					get: function get() {
						return getTimeProperty$1(this, "millisecond");
					}
				},
				{
					key: "microsecond",
					get: function get() {
						return getTimeProperty$1(this, "microsecond");
					}
				},
				{
					key: "nanosecond",
					get: function get() {
						return getTimeProperty$1(this, "nanosecond");
					}
				},
				{
					key: "era",
					get: function get() {
						return getCalendarProperty$3(this, "era");
					}
				},
				{
					key: "eraYear",
					get: function get() {
						return getCalendarProperty$3(this, "eraYear");
					}
				},
				{
					key: "dayOfWeek",
					get: function get() {
						return getCalendarProperty$3(this, "dayOfWeek");
					}
				},
				{
					key: "dayOfYear",
					get: function get() {
						return getCalendarProperty$3(this, "dayOfYear");
					}
				},
				{
					key: "weekOfYear",
					get: function get() {
						var e;
						return null === (e = getCalendarProperty$3(this, "weekOfYear")) || void 0 === e ? void 0 : e.week;
					}
				},
				{
					key: "yearOfWeek",
					get: function get() {
						var e;
						return null === (e = getCalendarProperty$3(this, "weekOfYear")) || void 0 === e ? void 0 : e.year;
					}
				},
				{
					key: "daysInWeek",
					get: function get() {
						return getCalendarProperty$3(this, "daysInWeek");
					}
				},
				{
					key: "daysInYear",
					get: function get() {
						return getCalendarProperty$3(this, "daysInYear");
					}
				},
				{
					key: "daysInMonth",
					get: function get() {
						return getCalendarProperty$3(this, "daysInMonth");
					}
				},
				{
					key: "monthsInYear",
					get: function get() {
						return getCalendarProperty$3(this, "monthsInYear");
					}
				},
				{
					key: "inLeapYear",
					get: function get() {
						return getCalendarProperty$3(this, "inLeapYear");
					}
				},
				{
					key: "with",
					value: function _with(e) {
						var t = arguments.length > 1 && void 0 !== arguments[1] ? arguments[1] : void 0;
						if (CheckReceiver(this, IsTemporalDateTime), !IsObject(e)) throw new TypeError("invalid argument");
						RejectTemporalLikeObject(e);
						var n = GetSlot(this, T), r = GetSlot(this, g), a = _objectSpread2(_objectSpread2({}, ISODateToFields(n, r.isoDate)), r.time);
						return CreateTemporalDateTime(InterpretTemporalDateTimeFields(n, a = CalendarMergeFields(n, a, PrepareCalendarFields(n, e, [
							"year",
							"month",
							"monthCode",
							"day"
						], [
							"hour",
							"minute",
							"second",
							"millisecond",
							"microsecond",
							"nanosecond"
						], "partial")), GetTemporalOverflowOption(GetOptionsObject(t))), n);
					}
				},
				{
					key: "withPlainTime",
					value: function withPlainTime() {
						var e = arguments.length > 0 && void 0 !== arguments[0] ? arguments[0] : void 0;
						CheckReceiver(this, IsTemporalDateTime);
						var t = ToTimeRecordOrMidnight(e);
						return CreateTemporalDateTime(CombineISODateAndTimeRecord(GetSlot(this, g).isoDate, t), GetSlot(this, T));
					}
				},
				{
					key: "withCalendar",
					value: function withCalendar(e) {
						CheckReceiver(this, IsTemporalDateTime);
						var t = ToTemporalCalendarIdentifier(e);
						return CreateTemporalDateTime(GetSlot(this, g), t);
					}
				},
				{
					key: "add",
					value: function add(e) {
						var t = arguments.length > 1 && void 0 !== arguments[1] ? arguments[1] : void 0;
						return CheckReceiver(this, IsTemporalDateTime), AddDurationToDateTime("add", this, e, t);
					}
				},
				{
					key: "subtract",
					value: function subtract(e) {
						var t = arguments.length > 1 && void 0 !== arguments[1] ? arguments[1] : void 0;
						return CheckReceiver(this, IsTemporalDateTime), AddDurationToDateTime("subtract", this, e, t);
					}
				},
				{
					key: "until",
					value: function until(e) {
						var t = arguments.length > 1 && void 0 !== arguments[1] ? arguments[1] : void 0;
						return CheckReceiver(this, IsTemporalDateTime), DifferenceTemporalPlainDateTime("until", this, e, t);
					}
				},
				{
					key: "since",
					value: function since(e) {
						var t = arguments.length > 1 && void 0 !== arguments[1] ? arguments[1] : void 0;
						return CheckReceiver(this, IsTemporalDateTime), DifferenceTemporalPlainDateTime("since", this, e, t);
					}
				},
				{
					key: "round",
					value: function round(e) {
						if (CheckReceiver(this, IsTemporalDateTime), void 0 === e) throw new TypeError("options parameter is required");
						var t = "string" == typeof e ? CreateOnePropObject("smallestUnit", e) : GetOptionsObject(e), n = GetTemporalRoundingIncrementOption(t), r = GetRoundingModeOption(t, "halfExpand"), a = GetTemporalUnitValuedOption(t, "smallestUnit", "time", We, ["day"]), o = {
							day: 1,
							hour: 24,
							minute: 60,
							second: 60,
							millisecond: 1e3,
							microsecond: 1e3,
							nanosecond: 1e3
						}[a];
						ValidateTemporalRoundingIncrement(n, o, 1 === o);
						var i = GetSlot(this, g);
						return CreateTemporalDateTime(1 === n && "nanosecond" === a ? i : RoundISODateTime(i, n, a, r), GetSlot(this, T));
					}
				},
				{
					key: "equals",
					value: function equals(e) {
						CheckReceiver(this, IsTemporalDateTime);
						var t = ToTemporalDateTime(e);
						return 0 === CompareISODateTime(GetSlot(this, g), GetSlot(t, g)) && CalendarEquals(GetSlot(this, T), GetSlot(t, T));
					}
				},
				{
					key: "toString",
					value: function toString() {
						var e = arguments.length > 0 && void 0 !== arguments[0] ? arguments[0] : void 0;
						CheckReceiver(this, IsTemporalDateTime);
						var t = GetOptionsObject(e), n = GetTemporalShowCalendarNameOption(t), r = GetTemporalFractionalSecondDigitsOption(t), a = GetRoundingModeOption(t, "trunc"), o = GetTemporalUnitValuedOption(t, "smallestUnit", "time", void 0);
						if ("hour" === o) throw new RangeError("smallestUnit must be a time unit other than \"hour\"");
						var i = ToSecondsStringPrecisionRecord(o, r), u = i.precision, s = i.unit, l = i.increment, c = RoundISODateTime(GetSlot(this, g), l, s, a);
						return RejectDateTimeRange(c), ISODateTimeToString(c, GetSlot(this, T), u, n);
					}
				},
				{
					key: "toJSON",
					value: function toJSON() {
						return CheckReceiver(this, IsTemporalDateTime), ISODateTimeToString(GetSlot(this, g), GetSlot(this, T), "auto");
					}
				},
				{
					key: "toLocaleString",
					value: function toLocaleString() {
						var e = arguments.length > 0 && void 0 !== arguments[0] ? arguments[0] : void 0, t = arguments.length > 1 && void 0 !== arguments[1] ? arguments[1] : void 0;
						return CheckReceiver(this, IsTemporalDateTime), new Lt(e, t).format(this);
					}
				},
				{
					key: "valueOf",
					value: function valueOf() {
						ValueOfThrows("PlainDateTime");
					}
				},
				{
					key: "toZonedDateTime",
					value: function toZonedDateTime(e) {
						var t = arguments.length > 1 && void 0 !== arguments[1] ? arguments[1] : void 0;
						CheckReceiver(this, IsTemporalDateTime);
						var n = ToTemporalTimeZoneIdentifier(e), r = GetTemporalDisambiguationOption(GetOptionsObject(t));
						return CreateTemporalZonedDateTime(GetEpochNanosecondsFor(n, GetSlot(this, g), r), n, GetSlot(this, T));
					}
				},
				{
					key: "toPlainDate",
					value: function toPlainDate() {
						return CheckReceiver(this, IsTemporalDateTime), CreateTemporalDate(GetSlot(this, g).isoDate, GetSlot(this, T));
					}
				},
				{
					key: "toPlainTime",
					value: function toPlainTime() {
						return CheckReceiver(this, IsTemporalDateTime), CreateTemporalTime(GetSlot(this, g).time);
					}
				}
			], [{
				key: "from",
				value: function from(e) {
					return ToTemporalDateTime(e, arguments.length > 1 && void 0 !== arguments[1] ? arguments[1] : void 0);
				}
			}, {
				key: "compare",
				value: function compare(e, t) {
					var n = ToTemporalDateTime(e), r = ToTemporalDateTime(t);
					return CompareISODateTime(GetSlot(n, g), GetSlot(r, g));
				}
			}]), PlainDateTime;
		}();
		function getCalendarProperty$3(e, t) {
			CheckReceiver(e, IsTemporalDateTime);
			var n = GetSlot(e, g).isoDate;
			return calendarImplForObj(e).isoToDate(n, _defineProperty({}, t, !0))[t];
		}
		function getTimeProperty$1(e, t) {
			return CheckReceiver(e, IsTemporalDateTime), GetSlot(e, g).time[t];
		}
		MakeIntrinsicClass(qt, "Temporal.PlainDateTime");
		var $t = function() {
			function Duration() {
				var e = arguments.length > 0 && void 0 !== arguments[0] ? arguments[0] : 0, t = arguments.length > 1 && void 0 !== arguments[1] ? arguments[1] : 0, n = arguments.length > 2 && void 0 !== arguments[2] ? arguments[2] : 0, r = arguments.length > 3 && void 0 !== arguments[3] ? arguments[3] : 0, a = arguments.length > 4 && void 0 !== arguments[4] ? arguments[4] : 0, o = arguments.length > 5 && void 0 !== arguments[5] ? arguments[5] : 0, i = arguments.length > 6 && void 0 !== arguments[6] ? arguments[6] : 0, u = arguments.length > 7 && void 0 !== arguments[7] ? arguments[7] : 0, s = arguments.length > 8 && void 0 !== arguments[8] ? arguments[8] : 0, l = arguments.length > 9 && void 0 !== arguments[9] ? arguments[9] : 0;
				_classCallCheck(this, Duration);
				var c = void 0 === e ? 0 : ToIntegerIfIntegral(e), d = void 0 === t ? 0 : ToIntegerIfIntegral(t), m = void 0 === n ? 0 : ToIntegerIfIntegral(n), h = void 0 === r ? 0 : ToIntegerIfIntegral(r), f = void 0 === a ? 0 : ToIntegerIfIntegral(a), p = void 0 === o ? 0 : ToIntegerIfIntegral(o), v = void 0 === i ? 0 : ToIntegerIfIntegral(i), D = void 0 === u ? 0 : ToIntegerIfIntegral(u), g = void 0 === s ? 0 : ToIntegerIfIntegral(s), y = void 0 === l ? 0 : ToIntegerIfIntegral(l);
				RejectDuration(c, d, m, h, f, p, v, D, g, y), Q(this), SetSlot(this, O, c), SetSlot(this, b, d), SetSlot(this, w, m), SetSlot(this, k, h), SetSlot(this, E, f), SetSlot(this, B, p), SetSlot(this, R, v), SetSlot(this, G, D), SetSlot(this, M, g), SetSlot(this, A, y);
			}
			return _createClass(Duration, [
				{
					key: "years",
					get: function get() {
						return CheckReceiver(this, IsTemporalDuration), GetSlot(this, O);
					}
				},
				{
					key: "months",
					get: function get() {
						return CheckReceiver(this, IsTemporalDuration), GetSlot(this, b);
					}
				},
				{
					key: "weeks",
					get: function get() {
						return CheckReceiver(this, IsTemporalDuration), GetSlot(this, w);
					}
				},
				{
					key: "days",
					get: function get() {
						return CheckReceiver(this, IsTemporalDuration), GetSlot(this, k);
					}
				},
				{
					key: "hours",
					get: function get() {
						return CheckReceiver(this, IsTemporalDuration), GetSlot(this, E);
					}
				},
				{
					key: "minutes",
					get: function get() {
						return CheckReceiver(this, IsTemporalDuration), GetSlot(this, B);
					}
				},
				{
					key: "seconds",
					get: function get() {
						return CheckReceiver(this, IsTemporalDuration), GetSlot(this, R);
					}
				},
				{
					key: "milliseconds",
					get: function get() {
						return CheckReceiver(this, IsTemporalDuration), GetSlot(this, G);
					}
				},
				{
					key: "microseconds",
					get: function get() {
						return CheckReceiver(this, IsTemporalDuration), GetSlot(this, M);
					}
				},
				{
					key: "nanoseconds",
					get: function get() {
						return CheckReceiver(this, IsTemporalDuration), GetSlot(this, A);
					}
				},
				{
					key: "sign",
					get: function get() {
						return CheckReceiver(this, IsTemporalDuration), DurationSign(this);
					}
				},
				{
					key: "blank",
					get: function get() {
						return CheckReceiver(this, IsTemporalDuration), 0 === DurationSign(this);
					}
				},
				{
					key: "with",
					value: function _with(e) {
						CheckReceiver(this, IsTemporalDuration);
						var t = ToTemporalPartialDurationRecord(e), n = t.years, r = void 0 === n ? GetSlot(this, O) : n, a = t.months, o = void 0 === a ? GetSlot(this, b) : a, i = t.weeks, u = void 0 === i ? GetSlot(this, w) : i, s = t.days, l = void 0 === s ? GetSlot(this, k) : s, c = t.hours, d = void 0 === c ? GetSlot(this, E) : c, m = t.minutes, h = void 0 === m ? GetSlot(this, B) : m, f = t.seconds, p = void 0 === f ? GetSlot(this, R) : f, v = t.milliseconds, D = void 0 === v ? GetSlot(this, G) : v, g = t.microseconds, y = void 0 === g ? GetSlot(this, M) : g, T = t.nanoseconds;
						return new Duration(r, o, u, l, d, h, p, D, y, void 0 === T ? GetSlot(this, A) : T);
					}
				},
				{
					key: "negated",
					value: function negated() {
						return CheckReceiver(this, IsTemporalDuration), CreateNegatedTemporalDuration(this);
					}
				},
				{
					key: "abs",
					value: function abs() {
						return CheckReceiver(this, IsTemporalDuration), new Duration(Math.abs(GetSlot(this, O)), Math.abs(GetSlot(this, b)), Math.abs(GetSlot(this, w)), Math.abs(GetSlot(this, k)), Math.abs(GetSlot(this, E)), Math.abs(GetSlot(this, B)), Math.abs(GetSlot(this, R)), Math.abs(GetSlot(this, G)), Math.abs(GetSlot(this, M)), Math.abs(GetSlot(this, A)));
					}
				},
				{
					key: "add",
					value: function add(e) {
						return CheckReceiver(this, IsTemporalDuration), AddDurations("add", this, e);
					}
				},
				{
					key: "subtract",
					value: function subtract(e) {
						return CheckReceiver(this, IsTemporalDuration), AddDurations("subtract", this, e);
					}
				},
				{
					key: "round",
					value: function round(e) {
						if (CheckReceiver(this, IsTemporalDuration), void 0 === e) throw new TypeError("options parameter is required");
						var t = DefaultTemporalLargestUnit(this), n = "string" == typeof e ? CreateOnePropObject("smallestUnit", e) : GetOptionsObject(e), r = GetTemporalUnitValuedOption(n, "largestUnit", "datetime", void 0, ["auto"]), a = GetTemporalRelativeToOption(n), o = a.plainRelativeTo, i = a.zonedRelativeTo, u = GetTemporalRoundingIncrementOption(n), s = GetRoundingModeOption(n, "halfExpand"), l = GetTemporalUnitValuedOption(n, "smallestUnit", "datetime", void 0), c = !0;
						l || (c = !1, l = "nanosecond");
						var d = LargerOfTwoTemporalUnits(t, l), m = !0;
						if (r || (m = !1, r = d), "auto" === r && (r = d), !c && !m) throw new RangeError("at least one of smallestUnit or largestUnit is required");
						if (LargerOfTwoTemporalUnits(r, l) !== r) throw new RangeError("largestUnit ".concat(r, " cannot be smaller than smallestUnit ").concat(l));
						var h = {
							hour: 24,
							minute: 60,
							second: 60,
							millisecond: 1e3,
							microsecond: 1e3,
							nanosecond: 1e3
						}[l];
						if (void 0 !== h && ValidateTemporalRoundingIncrement(u, h, !1), u > 1 && "date" === TemporalUnitCategory(l) && r !== l) throw new RangeError("For calendar units with roundingIncrement > 1, use largestUnit = smallestUnit");
						if (i) {
							var f = ToInternalDurationRecord(this), p = GetSlot(i, _), g = GetSlot(i, T), y = GetSlot(i, v);
							return f = DifferenceZonedDateTimeWithRounding(y, AddZonedDateTime(y, p, g, f), p, g, r, u, l, s), "date" === TemporalUnitCategory(r) && (r = "hour"), TemporalDurationFromInternal(f, r);
						}
						if (o) {
							var S = ToInternalDurationRecordWith24HourDays(this), I = AddTime({
								deltaDays: 0,
								hour: 0,
								minute: 0,
								second: 0,
								millisecond: 0,
								microsecond: 0,
								nanosecond: 0
							}, S.time), C = GetSlot(o, D), O = GetSlot(o, T), b = CalendarDateAdd(O, C, AdjustDateDurationRecord(S.date, I.deltaDays), "constrain");
							return TemporalDurationFromInternal(S = DifferencePlainDateTimeWithRounding(CombineISODateAndTimeRecord(C, {
								deltaDays: 0,
								hour: 0,
								minute: 0,
								second: 0,
								millisecond: 0,
								microsecond: 0,
								nanosecond: 0
							}), CombineISODateAndTimeRecord(b, I), O, r, u, l, s), r);
						}
						if (IsCalendarUnit(t)) throw new RangeError("a starting point is required for ".concat(t, "s balancing"));
						if (IsCalendarUnit(r)) throw new RangeError("a starting point is required for ".concat(r, "s balancing"));
						var w = ToInternalDurationRecordWith24HourDays(this);
						if ("day" === l) {
							var k = w.time.divmod(Te), E = k.quotient, B = k.remainder, R = w.date.days + E + TotalTimeDuration(B, "day");
							w = CombineDateAndTimeDuration({
								years: 0,
								months: 0,
								weeks: 0,
								days: R = RoundNumberToIncrement(R, u, s)
							}, te.ZERO);
						} else w = CombineDateAndTimeDuration({
							years: 0,
							months: 0,
							weeks: 0,
							days: 0
						}, RoundTimeDuration(w.time, u, l, s));
						return TemporalDurationFromInternal(w, r);
					}
				},
				{
					key: "total",
					value: function total(e) {
						if (CheckReceiver(this, IsTemporalDuration), void 0 === e) throw new TypeError("options argument is required");
						var n = "string" == typeof e ? CreateOnePropObject("unit", e) : GetOptionsObject(e), r = GetTemporalRelativeToOption(n), a = r.plainRelativeTo, o = r.zonedRelativeTo, i = GetTemporalUnitValuedOption(n, "unit", "datetime", We);
						if (o) {
							var u = ToInternalDurationRecord(this), s = GetSlot(o, _), l = GetSlot(o, T), c = GetSlot(o, v);
							return function DifferenceZonedDateTimeWithTotal(e, t, n, r, a) {
								return "time" === TemporalUnitCategory(a) ? TotalTimeDuration(te.fromEpochNsDiff(t, e), a) : TotalRelativeDuration(DifferenceZonedDateTime(e, t, n, r, a), t, GetISODateTimeFor(n, e), n, r, a);
							}(c, AddZonedDateTime(c, s, l, u), s, l, i);
						}
						if (a) {
							var d = ToInternalDurationRecordWith24HourDays(this), m = AddTime({
								deltaDays: 0,
								hour: 0,
								minute: 0,
								second: 0,
								millisecond: 0,
								microsecond: 0,
								nanosecond: 0
							}, d.time), h = GetSlot(a, D), f = GetSlot(a, T), p = CalendarDateAdd(f, h, AdjustDateDurationRecord(d.date, m.deltaDays), "constrain");
							return function DifferencePlainDateTimeWithTotal(e, n, r, a) {
								if (0 == CompareISODateTime(e, n)) return 0;
								RejectDateTimeRange(e), RejectDateTimeRange(n);
								var o = DifferenceISODateTime(e, n, r, a);
								return "nanosecond" === a ? t.toNumber(o.time.totalNs) : TotalRelativeDuration(o, GetUTCEpochNanoseconds(n), e, null, r, a);
							}(CombineISODateAndTimeRecord(h, {
								deltaDays: 0,
								hour: 0,
								minute: 0,
								second: 0,
								millisecond: 0,
								microsecond: 0,
								nanosecond: 0
							}), CombineISODateAndTimeRecord(p, m), f, i);
						}
						var g = DefaultTemporalLargestUnit(this);
						if (IsCalendarUnit(g)) throw new RangeError("a starting point is required for ".concat(g, "s total"));
						if (IsCalendarUnit(i)) throw new RangeError("a starting point is required for ".concat(i, "s total"));
						return TotalTimeDuration(ToInternalDurationRecordWith24HourDays(this).time, i);
					}
				},
				{
					key: "toString",
					value: function toString() {
						var e = arguments.length > 0 && void 0 !== arguments[0] ? arguments[0] : void 0;
						CheckReceiver(this, IsTemporalDuration);
						var t = GetOptionsObject(e), n = GetTemporalFractionalSecondDigitsOption(t), r = GetRoundingModeOption(t, "trunc"), a = GetTemporalUnitValuedOption(t, "smallestUnit", "time", void 0);
						if ("hour" === a || "minute" === a) throw new RangeError("smallestUnit must be a time unit other than \"hours\" or \"minutes\"");
						var o = ToSecondsStringPrecisionRecord(a, n), i = o.precision, u = o.unit, s = o.increment;
						if ("nanosecond" === u && 1 === s) return TemporalDurationToString(this, i);
						var l = DefaultTemporalLargestUnit(this), c = ToInternalDurationRecord(this), d = RoundTimeDuration(c.time, s, u, r);
						return TemporalDurationToString(TemporalDurationFromInternal(c = CombineDateAndTimeDuration(c.date, d), LargerOfTwoTemporalUnits(l, "second")), i);
					}
				},
				{
					key: "toJSON",
					value: function toJSON() {
						return CheckReceiver(this, IsTemporalDuration), TemporalDurationToString(this, "auto");
					}
				},
				{
					key: "toLocaleString",
					value: function toLocaleString() {
						var e = arguments.length > 0 && void 0 !== arguments[0] ? arguments[0] : void 0, t = arguments.length > 1 && void 0 !== arguments[1] ? arguments[1] : void 0;
						if (CheckReceiver(this, IsTemporalDuration), "function" == typeof Intl.DurationFormat) {
							var n = new Intl.DurationFormat(e, t);
							return ModifiedIntlDurationFormatPrototypeFormat.call(n, this);
						}
						return console.warn("Temporal.Duration.prototype.toLocaleString() requires Intl.DurationFormat."), TemporalDurationToString(this, "auto");
					}
				},
				{
					key: "valueOf",
					value: function valueOf() {
						ValueOfThrows("Duration");
					}
				}
			], [{
				key: "from",
				value: function from(e) {
					return ToTemporalDuration(e);
				}
			}, {
				key: "compare",
				value: function compare(e, n) {
					var r = arguments.length > 2 && void 0 !== arguments[2] ? arguments[2] : void 0, a = ToTemporalDuration(e), o = ToTemporalDuration(n), i = GetTemporalRelativeToOption(GetOptionsObject(r)), u = i.plainRelativeTo, s = i.zonedRelativeTo;
					if (GetSlot(a, O) === GetSlot(o, O) && GetSlot(a, b) === GetSlot(o, b) && GetSlot(a, w) === GetSlot(o, w) && GetSlot(a, k) === GetSlot(o, k) && GetSlot(a, E) === GetSlot(o, E) && GetSlot(a, B) === GetSlot(o, B) && GetSlot(a, R) === GetSlot(o, R) && GetSlot(a, G) === GetSlot(o, G) && GetSlot(a, M) === GetSlot(o, M) && GetSlot(a, A) === GetSlot(o, A)) return 0;
					var l = DefaultTemporalLargestUnit(a), c = DefaultTemporalLargestUnit(o), d = ToInternalDurationRecord(a), m = ToInternalDurationRecord(o);
					if (s && ("date" === TemporalUnitCategory(l) || "date" === TemporalUnitCategory(c))) {
						var h = GetSlot(s, _), f = GetSlot(s, T), p = GetSlot(s, v), D = AddZonedDateTime(p, h, f, d), g = AddZonedDateTime(p, h, f, m);
						return ComparisonResult(t.toNumber(t.subtract(D, g)));
					}
					var y = d.date.days, S = m.date.days;
					if (IsCalendarUnit(l) || IsCalendarUnit(c)) {
						if (!u) throw new RangeError("A starting point is required for years, months, or weeks comparison");
						y = DateDurationDays(d.date, u), S = DateDurationDays(m.date, u);
					}
					var I = d.time.add24HourDays(y), C = m.time.add24HourDays(S);
					return I.cmp(C);
				}
			}]), Duration;
		}();
		MakeIntrinsicClass($t, "Temporal.Duration");
		var Vt = function() {
			function PlainMonthDay(e, t) {
				var n = arguments.length > 2 && void 0 !== arguments[2] ? arguments[2] : "iso8601", r = arguments.length > 3 && void 0 !== arguments[3] ? arguments[3] : 1972;
				_classCallCheck(this, PlainMonthDay);
				var a = ToIntegerWithTruncation(e), o = ToIntegerWithTruncation(t), i = CanonicalizeCalendar(void 0 === n ? "iso8601" : RequireString(n)), u = ToIntegerWithTruncation(r);
				RejectISODate(u, a, o), CreateTemporalMonthDaySlots(this, {
					year: u,
					month: a,
					day: o
				}, i);
			}
			return _createClass(PlainMonthDay, [
				{
					key: "monthCode",
					get: function get() {
						return getCalendarProperty$2(this, "monthCode");
					}
				},
				{
					key: "day",
					get: function get() {
						return getCalendarProperty$2(this, "day");
					}
				},
				{
					key: "calendarId",
					get: function get() {
						return CheckReceiver(this, IsTemporalMonthDay), GetSlot(this, T);
					}
				},
				{
					key: "with",
					value: function _with(e) {
						var t = arguments.length > 1 && void 0 !== arguments[1] ? arguments[1] : void 0;
						if (CheckReceiver(this, IsTemporalMonthDay), !IsObject(e)) throw new TypeError("invalid argument");
						RejectTemporalLikeObject(e);
						var n = GetSlot(this, T), r = ISODateToFields(n, GetSlot(this, D), "month-day");
						return CreateTemporalMonthDay(CalendarMonthDayFromFields(n, r = CalendarMergeFields(n, r, PrepareCalendarFields(n, e, [
							"year",
							"month",
							"monthCode",
							"day"
						], [], "partial")), GetTemporalOverflowOption(GetOptionsObject(t))), n);
					}
				},
				{
					key: "equals",
					value: function equals(e) {
						CheckReceiver(this, IsTemporalMonthDay);
						var t = ToTemporalMonthDay(e);
						return 0 === CompareISODate(GetSlot(this, D), GetSlot(t, D)) && CalendarEquals(GetSlot(this, T), GetSlot(t, T));
					}
				},
				{
					key: "toString",
					value: function toString() {
						var e = arguments.length > 0 && void 0 !== arguments[0] ? arguments[0] : void 0;
						return CheckReceiver(this, IsTemporalMonthDay), TemporalMonthDayToString(this, GetTemporalShowCalendarNameOption(GetOptionsObject(e)));
					}
				},
				{
					key: "toJSON",
					value: function toJSON() {
						return CheckReceiver(this, IsTemporalMonthDay), TemporalMonthDayToString(this);
					}
				},
				{
					key: "toLocaleString",
					value: function toLocaleString() {
						var e = arguments.length > 0 && void 0 !== arguments[0] ? arguments[0] : void 0, t = arguments.length > 1 && void 0 !== arguments[1] ? arguments[1] : void 0;
						return CheckReceiver(this, IsTemporalMonthDay), new Lt(e, t).format(this);
					}
				},
				{
					key: "valueOf",
					value: function valueOf() {
						ValueOfThrows("PlainMonthDay");
					}
				},
				{
					key: "toPlainDate",
					value: function toPlainDate(e) {
						if (CheckReceiver(this, IsTemporalMonthDay), !IsObject(e)) throw new TypeError("argument should be an object");
						var t = GetSlot(this, T);
						return CreateTemporalDate(CalendarDateFromFields(t, CalendarMergeFields(t, ISODateToFields(t, GetSlot(this, D), "month-day"), PrepareCalendarFields(t, e, ["year"], [], [])), "constrain"), t);
					}
				}
			], [{
				key: "from",
				value: function from(e) {
					return ToTemporalMonthDay(e, arguments.length > 1 && void 0 !== arguments[1] ? arguments[1] : void 0);
				}
			}]), PlainMonthDay;
		}();
		function getCalendarProperty$2(e, t) {
			CheckReceiver(e, IsTemporalMonthDay);
			var n = GetSlot(e, D);
			return calendarImplForObj(e).isoToDate(n, _defineProperty({}, t, !0))[t];
		}
		function SystemDateTime(e) {
			return GetISODateTimeFor(e, Ve());
		}
		MakeIntrinsicClass(Vt, "Temporal.PlainMonthDay");
		var Kt = _defineProperty({
			instant: function instant() {
				return CreateTemporalInstant(Ve());
			},
			plainDateTimeISO: function plainDateTimeISO() {
				return CreateTemporalDateTime(SystemDateTime(ToTemporalTimeZoneIdentifier(arguments.length > 0 && void 0 !== arguments[0] ? arguments[0] : DefaultTimeZone())), "iso8601");
			},
			plainDateISO: function plainDateISO() {
				return CreateTemporalDate(SystemDateTime(ToTemporalTimeZoneIdentifier(arguments.length > 0 && void 0 !== arguments[0] ? arguments[0] : DefaultTimeZone())).isoDate, "iso8601");
			},
			plainTimeISO: function plainTimeISO() {
				return CreateTemporalTime(SystemDateTime(ToTemporalTimeZoneIdentifier(arguments.length > 0 && void 0 !== arguments[0] ? arguments[0] : DefaultTimeZone())).time);
			},
			timeZoneId: function timeZoneId() {
				return DefaultTimeZone();
			},
			zonedDateTimeISO: function zonedDateTimeISO() {
				var e = ToTemporalTimeZoneIdentifier(arguments.length > 0 && void 0 !== arguments[0] ? arguments[0] : DefaultTimeZone());
				return CreateTemporalZonedDateTime(Ve(), e, "iso8601");
			}
		}, Symbol.toStringTag, "Temporal.Now");
		Object.defineProperty(Kt, Symbol.toStringTag, {
			value: "Temporal.Now",
			writable: !1,
			enumerable: !1,
			configurable: !0
		});
		var Xt = function() {
			function PlainTime() {
				var e = arguments.length > 0 && void 0 !== arguments[0] ? arguments[0] : 0, t = arguments.length > 1 && void 0 !== arguments[1] ? arguments[1] : 0, n = arguments.length > 2 && void 0 !== arguments[2] ? arguments[2] : 0, r = arguments.length > 3 && void 0 !== arguments[3] ? arguments[3] : 0, a = arguments.length > 4 && void 0 !== arguments[4] ? arguments[4] : 0, o = arguments.length > 5 && void 0 !== arguments[5] ? arguments[5] : 0;
				_classCallCheck(this, PlainTime);
				var i = void 0 === e ? 0 : ToIntegerWithTruncation(e), u = void 0 === t ? 0 : ToIntegerWithTruncation(t), s = void 0 === n ? 0 : ToIntegerWithTruncation(n), l = void 0 === r ? 0 : ToIntegerWithTruncation(r), c = void 0 === a ? 0 : ToIntegerWithTruncation(a), d = void 0 === o ? 0 : ToIntegerWithTruncation(o);
				RejectTime(i, u, s, l, c, d), CreateTemporalTimeSlots(this, {
					hour: i,
					minute: u,
					second: s,
					millisecond: l,
					microsecond: c,
					nanosecond: d
				});
			}
			return _createClass(PlainTime, [
				{
					key: "hour",
					get: function get() {
						return CheckReceiver(this, IsTemporalTime), GetSlot(this, y).hour;
					}
				},
				{
					key: "minute",
					get: function get() {
						return CheckReceiver(this, IsTemporalTime), GetSlot(this, y).minute;
					}
				},
				{
					key: "second",
					get: function get() {
						return CheckReceiver(this, IsTemporalTime), GetSlot(this, y).second;
					}
				},
				{
					key: "millisecond",
					get: function get() {
						return CheckReceiver(this, IsTemporalTime), GetSlot(this, y).millisecond;
					}
				},
				{
					key: "microsecond",
					get: function get() {
						return CheckReceiver(this, IsTemporalTime), GetSlot(this, y).microsecond;
					}
				},
				{
					key: "nanosecond",
					get: function get() {
						return CheckReceiver(this, IsTemporalTime), GetSlot(this, y).nanosecond;
					}
				},
				{
					key: "with",
					value: function _with(e) {
						var t = arguments.length > 1 && void 0 !== arguments[1] ? arguments[1] : void 0;
						if (CheckReceiver(this, IsTemporalTime), !IsObject(e)) throw new TypeError("invalid argument");
						RejectTemporalLikeObject(e);
						var n = ToTemporalTimeRecord(e, "partial"), r = ToTemporalTimeRecord(this), a = Object.assign(r, n), o = a.hour, i = a.minute, u = a.second, s = a.millisecond, l = a.microsecond, c = a.nanosecond, d = RegulateTime(o, i, u, s, l, c, GetTemporalOverflowOption(GetOptionsObject(t)));
						return new PlainTime(o = d.hour, i = d.minute, u = d.second, s = d.millisecond, l = d.microsecond, c = d.nanosecond);
					}
				},
				{
					key: "add",
					value: function add(e) {
						return CheckReceiver(this, IsTemporalTime), AddDurationToTime("add", this, e);
					}
				},
				{
					key: "subtract",
					value: function subtract(e) {
						return CheckReceiver(this, IsTemporalTime), AddDurationToTime("subtract", this, e);
					}
				},
				{
					key: "until",
					value: function until(e) {
						var t = arguments.length > 1 && void 0 !== arguments[1] ? arguments[1] : void 0;
						return CheckReceiver(this, IsTemporalTime), DifferenceTemporalPlainTime("until", this, e, t);
					}
				},
				{
					key: "since",
					value: function since(e) {
						var t = arguments.length > 1 && void 0 !== arguments[1] ? arguments[1] : void 0;
						return CheckReceiver(this, IsTemporalTime), DifferenceTemporalPlainTime("since", this, e, t);
					}
				},
				{
					key: "round",
					value: function round(e) {
						if (CheckReceiver(this, IsTemporalTime), void 0 === e) throw new TypeError("options parameter is required");
						var t = "string" == typeof e ? CreateOnePropObject("smallestUnit", e) : GetOptionsObject(e), n = GetTemporalRoundingIncrementOption(t), r = GetRoundingModeOption(t, "halfExpand"), a = GetTemporalUnitValuedOption(t, "smallestUnit", "time", We);
						return ValidateTemporalRoundingIncrement(n, {
							hour: 24,
							minute: 60,
							second: 60,
							millisecond: 1e3,
							microsecond: 1e3,
							nanosecond: 1e3
						}[a], !1), CreateTemporalTime(RoundTime(GetSlot(this, y), n, a, r));
					}
				},
				{
					key: "equals",
					value: function equals(e) {
						CheckReceiver(this, IsTemporalTime);
						var t = ToTemporalTime(e);
						return 0 === CompareTimeRecord(GetSlot(this, y), GetSlot(t, y));
					}
				},
				{
					key: "toString",
					value: function toString() {
						var e = arguments.length > 0 && void 0 !== arguments[0] ? arguments[0] : void 0;
						CheckReceiver(this, IsTemporalTime);
						var t = GetOptionsObject(e), n = GetTemporalFractionalSecondDigitsOption(t), r = GetRoundingModeOption(t, "trunc"), a = GetTemporalUnitValuedOption(t, "smallestUnit", "time", void 0);
						if ("hour" === a) throw new RangeError("smallestUnit must be a time unit other than \"hour\"");
						var o = ToSecondsStringPrecisionRecord(a, n), i = o.precision, u = o.unit, s = o.increment;
						return TimeRecordToString(RoundTime(GetSlot(this, y), s, u, r), i);
					}
				},
				{
					key: "toJSON",
					value: function toJSON() {
						return CheckReceiver(this, IsTemporalTime), TimeRecordToString(GetSlot(this, y), "auto");
					}
				},
				{
					key: "toLocaleString",
					value: function toLocaleString() {
						var e = arguments.length > 0 && void 0 !== arguments[0] ? arguments[0] : void 0, t = arguments.length > 1 && void 0 !== arguments[1] ? arguments[1] : void 0;
						return CheckReceiver(this, IsTemporalTime), new Lt(e, t).format(this);
					}
				},
				{
					key: "valueOf",
					value: function valueOf() {
						ValueOfThrows("PlainTime");
					}
				}
			], [{
				key: "from",
				value: function from(e) {
					return ToTemporalTime(e, arguments.length > 1 && void 0 !== arguments[1] ? arguments[1] : void 0);
				}
			}, {
				key: "compare",
				value: function compare(e, t) {
					var n = ToTemporalTime(e), r = ToTemporalTime(t);
					return CompareTimeRecord(GetSlot(n, y), GetSlot(r, y));
				}
			}]), PlainTime;
		}();
		MakeIntrinsicClass(Xt, "Temporal.PlainTime");
		var Qt = function() {
			function PlainYearMonth(e, t) {
				var n = arguments.length > 2 && void 0 !== arguments[2] ? arguments[2] : "iso8601", r = arguments.length > 3 && void 0 !== arguments[3] ? arguments[3] : 1;
				_classCallCheck(this, PlainYearMonth);
				var a = ToIntegerWithTruncation(e), o = ToIntegerWithTruncation(t), i = CanonicalizeCalendar(void 0 === n ? "iso8601" : RequireString(n)), u = ToIntegerWithTruncation(r);
				RejectISODate(a, o, u), CreateTemporalYearMonthSlots(this, {
					year: a,
					month: o,
					day: u
				}, i);
			}
			return _createClass(PlainYearMonth, [
				{
					key: "year",
					get: function get() {
						return getCalendarProperty$1(this, "year");
					}
				},
				{
					key: "month",
					get: function get() {
						return getCalendarProperty$1(this, "month");
					}
				},
				{
					key: "monthCode",
					get: function get() {
						return getCalendarProperty$1(this, "monthCode");
					}
				},
				{
					key: "calendarId",
					get: function get() {
						return CheckReceiver(this, IsTemporalYearMonth), GetSlot(this, T);
					}
				},
				{
					key: "era",
					get: function get() {
						return getCalendarProperty$1(this, "era");
					}
				},
				{
					key: "eraYear",
					get: function get() {
						return getCalendarProperty$1(this, "eraYear");
					}
				},
				{
					key: "daysInMonth",
					get: function get() {
						return getCalendarProperty$1(this, "daysInMonth");
					}
				},
				{
					key: "daysInYear",
					get: function get() {
						return getCalendarProperty$1(this, "daysInYear");
					}
				},
				{
					key: "monthsInYear",
					get: function get() {
						return getCalendarProperty$1(this, "monthsInYear");
					}
				},
				{
					key: "inLeapYear",
					get: function get() {
						return getCalendarProperty$1(this, "inLeapYear");
					}
				},
				{
					key: "with",
					value: function _with(e) {
						var t = arguments.length > 1 && void 0 !== arguments[1] ? arguments[1] : void 0;
						if (CheckReceiver(this, IsTemporalYearMonth), !IsObject(e)) throw new TypeError("invalid argument");
						RejectTemporalLikeObject(e);
						var n = GetSlot(this, T), r = ISODateToFields(n, GetSlot(this, D), "year-month");
						return CreateTemporalYearMonth(CalendarYearMonthFromFields(n, r = CalendarMergeFields(n, r, PrepareCalendarFields(n, e, [
							"year",
							"month",
							"monthCode"
						], [], "partial")), GetTemporalOverflowOption(GetOptionsObject(t))), n);
					}
				},
				{
					key: "add",
					value: function add(e) {
						var t = arguments.length > 1 && void 0 !== arguments[1] ? arguments[1] : void 0;
						return CheckReceiver(this, IsTemporalYearMonth), AddDurationToYearMonth("add", this, e, t);
					}
				},
				{
					key: "subtract",
					value: function subtract(e) {
						var t = arguments.length > 1 && void 0 !== arguments[1] ? arguments[1] : void 0;
						return CheckReceiver(this, IsTemporalYearMonth), AddDurationToYearMonth("subtract", this, e, t);
					}
				},
				{
					key: "until",
					value: function until(e) {
						var t = arguments.length > 1 && void 0 !== arguments[1] ? arguments[1] : void 0;
						return CheckReceiver(this, IsTemporalYearMonth), DifferenceTemporalPlainYearMonth("until", this, e, t);
					}
				},
				{
					key: "since",
					value: function since(e) {
						var t = arguments.length > 1 && void 0 !== arguments[1] ? arguments[1] : void 0;
						return CheckReceiver(this, IsTemporalYearMonth), DifferenceTemporalPlainYearMonth("since", this, e, t);
					}
				},
				{
					key: "equals",
					value: function equals(e) {
						CheckReceiver(this, IsTemporalYearMonth);
						var t = ToTemporalYearMonth(e);
						return 0 === CompareISODate(GetSlot(this, D), GetSlot(t, D)) && CalendarEquals(GetSlot(this, T), GetSlot(t, T));
					}
				},
				{
					key: "toString",
					value: function toString() {
						var e = arguments.length > 0 && void 0 !== arguments[0] ? arguments[0] : void 0;
						return CheckReceiver(this, IsTemporalYearMonth), TemporalYearMonthToString(this, GetTemporalShowCalendarNameOption(GetOptionsObject(e)));
					}
				},
				{
					key: "toJSON",
					value: function toJSON() {
						return CheckReceiver(this, IsTemporalYearMonth), TemporalYearMonthToString(this);
					}
				},
				{
					key: "toLocaleString",
					value: function toLocaleString() {
						var e = arguments.length > 0 && void 0 !== arguments[0] ? arguments[0] : void 0, t = arguments.length > 1 && void 0 !== arguments[1] ? arguments[1] : void 0;
						return CheckReceiver(this, IsTemporalYearMonth), new Lt(e, t).format(this);
					}
				},
				{
					key: "valueOf",
					value: function valueOf() {
						ValueOfThrows("PlainYearMonth");
					}
				},
				{
					key: "toPlainDate",
					value: function toPlainDate(e) {
						if (CheckReceiver(this, IsTemporalYearMonth), !IsObject(e)) throw new TypeError("argument should be an object");
						var t = GetSlot(this, T);
						return CreateTemporalDate(CalendarDateFromFields(t, CalendarMergeFields(t, ISODateToFields(t, GetSlot(this, D), "year-month"), PrepareCalendarFields(t, e, ["day"], [], [])), "constrain"), t);
					}
				}
			], [{
				key: "from",
				value: function from(e) {
					return ToTemporalYearMonth(e, arguments.length > 1 && void 0 !== arguments[1] ? arguments[1] : void 0);
				}
			}, {
				key: "compare",
				value: function compare(e, t) {
					var n = ToTemporalYearMonth(e), r = ToTemporalYearMonth(t);
					return CompareISODate(GetSlot(n, D), GetSlot(r, D));
				}
			}]), PlainYearMonth;
		}();
		function getCalendarProperty$1(e, t) {
			CheckReceiver(e, IsTemporalYearMonth);
			var n = GetSlot(e, D);
			return calendarImplForObj(e).isoToDate(n, _defineProperty({}, t, !0))[t];
		}
		MakeIntrinsicClass(Qt, "Temporal.PlainYearMonth");
		var en = Lt.prototype.resolvedOptions, tn = function() {
			function ZonedDateTime(e, t) {
				var n = arguments.length > 2 && void 0 !== arguments[2] ? arguments[2] : "iso8601";
				if (_classCallCheck(this, ZonedDateTime), arguments.length < 1) throw new TypeError("missing argument: epochNanoseconds is required");
				var r = ToBigInt(e), a = RequireString(t), o = ParseTimeZoneIdentifier(a), i = o.tzName, u = o.offsetMinutes;
				if (void 0 === u) {
					var s = GetAvailableNamedTimeZoneIdentifier(i);
					if (!s) throw new RangeError("unknown time zone ".concat(i));
					a = s.identifier;
				} else a = FormatOffsetTimeZoneIdentifier(u);
				CreateTemporalZonedDateTimeSlots(this, r, a, CanonicalizeCalendar(void 0 === n ? "iso8601" : RequireString(n)));
			}
			return _createClass(ZonedDateTime, [
				{
					key: "calendarId",
					get: function get() {
						return CheckReceiver(this, IsTemporalZonedDateTime), GetSlot(this, T);
					}
				},
				{
					key: "timeZoneId",
					get: function get() {
						return CheckReceiver(this, IsTemporalZonedDateTime), GetSlot(this, _);
					}
				},
				{
					key: "year",
					get: function get() {
						return getCalendarProperty(this, "year");
					}
				},
				{
					key: "month",
					get: function get() {
						return getCalendarProperty(this, "month");
					}
				},
				{
					key: "monthCode",
					get: function get() {
						return getCalendarProperty(this, "monthCode");
					}
				},
				{
					key: "day",
					get: function get() {
						return getCalendarProperty(this, "day");
					}
				},
				{
					key: "hour",
					get: function get() {
						return getTimeProperty(this, "hour");
					}
				},
				{
					key: "minute",
					get: function get() {
						return getTimeProperty(this, "minute");
					}
				},
				{
					key: "second",
					get: function get() {
						return getTimeProperty(this, "second");
					}
				},
				{
					key: "millisecond",
					get: function get() {
						return getTimeProperty(this, "millisecond");
					}
				},
				{
					key: "microsecond",
					get: function get() {
						return getTimeProperty(this, "microsecond");
					}
				},
				{
					key: "nanosecond",
					get: function get() {
						return getTimeProperty(this, "nanosecond");
					}
				},
				{
					key: "era",
					get: function get() {
						return getCalendarProperty(this, "era");
					}
				},
				{
					key: "eraYear",
					get: function get() {
						return getCalendarProperty(this, "eraYear");
					}
				},
				{
					key: "epochMilliseconds",
					get: function get() {
						return CheckReceiver(this, IsTemporalZonedDateTime), epochNsToMs(GetSlot(this, v), "floor");
					}
				},
				{
					key: "epochNanoseconds",
					get: function get() {
						return CheckReceiver(this, IsTemporalZonedDateTime), ToBigIntExternal(GetSlot(this, v));
					}
				},
				{
					key: "dayOfWeek",
					get: function get() {
						return getCalendarProperty(this, "dayOfWeek");
					}
				},
				{
					key: "dayOfYear",
					get: function get() {
						return getCalendarProperty(this, "dayOfYear");
					}
				},
				{
					key: "weekOfYear",
					get: function get() {
						var e;
						return null === (e = getCalendarProperty(this, "weekOfYear")) || void 0 === e ? void 0 : e.week;
					}
				},
				{
					key: "yearOfWeek",
					get: function get() {
						var e;
						return null === (e = getCalendarProperty(this, "weekOfYear")) || void 0 === e ? void 0 : e.year;
					}
				},
				{
					key: "hoursInDay",
					get: function get() {
						CheckReceiver(this, IsTemporalZonedDateTime);
						var e = GetSlot(this, _), t = dateTime(this).isoDate, n = BalanceISODate(t.year, t.month, t.day + 1), r = GetStartOfDay(e, t), a = GetStartOfDay(e, n);
						return TotalTimeDuration(te.fromEpochNsDiff(a, r), "hour");
					}
				},
				{
					key: "daysInWeek",
					get: function get() {
						return getCalendarProperty(this, "daysInWeek");
					}
				},
				{
					key: "daysInMonth",
					get: function get() {
						return getCalendarProperty(this, "daysInMonth");
					}
				},
				{
					key: "daysInYear",
					get: function get() {
						return getCalendarProperty(this, "daysInYear");
					}
				},
				{
					key: "monthsInYear",
					get: function get() {
						return getCalendarProperty(this, "monthsInYear");
					}
				},
				{
					key: "inLeapYear",
					get: function get() {
						return getCalendarProperty(this, "inLeapYear");
					}
				},
				{
					key: "offset",
					get: function get() {
						return CheckReceiver(this, IsTemporalZonedDateTime), FormatUTCOffsetNanoseconds(GetOffsetNanosecondsFor(GetSlot(this, _), GetSlot(this, v)));
					}
				},
				{
					key: "offsetNanoseconds",
					get: function get() {
						return CheckReceiver(this, IsTemporalZonedDateTime), GetOffsetNanosecondsFor(GetSlot(this, _), GetSlot(this, v));
					}
				},
				{
					key: "with",
					value: function _with(e) {
						var t = arguments.length > 1 && void 0 !== arguments[1] ? arguments[1] : void 0;
						if (CheckReceiver(this, IsTemporalZonedDateTime), !IsObject(e)) throw new TypeError("invalid zoned-date-time-like");
						RejectTemporalLikeObject(e);
						var n = GetSlot(this, T), r = GetSlot(this, _), a = GetOffsetNanosecondsFor(r, GetSlot(this, v)), o = dateTime(this), i = _objectSpread2(_objectSpread2(_objectSpread2({}, ISODateToFields(n, o.isoDate)), o.time), {}, { offset: FormatUTCOffsetNanoseconds(a) });
						i = CalendarMergeFields(n, i, PrepareCalendarFields(n, e, [
							"year",
							"month",
							"monthCode",
							"day"
						], [
							"hour",
							"minute",
							"second",
							"millisecond",
							"microsecond",
							"nanosecond",
							"offset"
						], "partial"));
						var u = GetOptionsObject(t), s = GetTemporalDisambiguationOption(u), l = GetTemporalOffsetOption(u, "prefer"), c = InterpretTemporalDateTimeFields(n, i, GetTemporalOverflowOption(u)), d = ParseDateTimeUTCOffset(i.offset);
						return CreateTemporalZonedDateTime(InterpretISODateTimeOffset(c.isoDate, c.time, "option", d, r, s, l, !1), r, n);
					}
				},
				{
					key: "withPlainTime",
					value: function withPlainTime() {
						var e = arguments.length > 0 && void 0 !== arguments[0] ? arguments[0] : void 0;
						CheckReceiver(this, IsTemporalZonedDateTime);
						var t = GetSlot(this, _), n = GetSlot(this, T), r = dateTime(this).isoDate;
						return CreateTemporalZonedDateTime(void 0 === e ? GetStartOfDay(t, r) : GetEpochNanosecondsFor(t, CombineISODateAndTimeRecord(r, GetSlot(ToTemporalTime(e), y)), "compatible"), t, n);
					}
				},
				{
					key: "withTimeZone",
					value: function withTimeZone(e) {
						CheckReceiver(this, IsTemporalZonedDateTime);
						var t = ToTemporalTimeZoneIdentifier(e);
						return CreateTemporalZonedDateTime(GetSlot(this, v), t, GetSlot(this, T));
					}
				},
				{
					key: "withCalendar",
					value: function withCalendar(e) {
						CheckReceiver(this, IsTemporalZonedDateTime);
						var t = ToTemporalCalendarIdentifier(e);
						return CreateTemporalZonedDateTime(GetSlot(this, v), GetSlot(this, _), t);
					}
				},
				{
					key: "add",
					value: function add(e) {
						var t = arguments.length > 1 && void 0 !== arguments[1] ? arguments[1] : void 0;
						return CheckReceiver(this, IsTemporalZonedDateTime), AddDurationToZonedDateTime("add", this, e, t);
					}
				},
				{
					key: "subtract",
					value: function subtract(e) {
						var t = arguments.length > 1 && void 0 !== arguments[1] ? arguments[1] : void 0;
						return CheckReceiver(this, IsTemporalZonedDateTime), AddDurationToZonedDateTime("subtract", this, e, t);
					}
				},
				{
					key: "until",
					value: function until(e) {
						var t = arguments.length > 1 && void 0 !== arguments[1] ? arguments[1] : void 0;
						return CheckReceiver(this, IsTemporalZonedDateTime), DifferenceTemporalZonedDateTime("until", this, e, t);
					}
				},
				{
					key: "since",
					value: function since(e) {
						var t = arguments.length > 1 && void 0 !== arguments[1] ? arguments[1] : void 0;
						return CheckReceiver(this, IsTemporalZonedDateTime), DifferenceTemporalZonedDateTime("since", this, e, t);
					}
				},
				{
					key: "round",
					value: function round(e) {
						if (CheckReceiver(this, IsTemporalZonedDateTime), void 0 === e) throw new TypeError("options parameter is required");
						var n = "string" == typeof e ? CreateOnePropObject("smallestUnit", e) : GetOptionsObject(e), r = GetTemporalRoundingIncrementOption(n), a = GetRoundingModeOption(n, "halfExpand"), o = GetTemporalUnitValuedOption(n, "smallestUnit", "time", We, ["day"]), i = {
							day: 1,
							hour: 24,
							minute: 60,
							second: 60,
							millisecond: 1e3,
							microsecond: 1e3,
							nanosecond: 1e3
						}[o];
						if (ValidateTemporalRoundingIncrement(r, i, 1 === i), "nanosecond" === o && 1 === r) return CreateTemporalZonedDateTime(GetSlot(this, v), GetSlot(this, _), GetSlot(this, T));
						var u, s = GetSlot(this, _), l = GetSlot(this, v), c = dateTime(this);
						if ("day" === o) {
							var d = c.isoDate, m = BalanceISODate(d.year, d.month, d.day + 1), h = GetStartOfDay(s, d), f = GetStartOfDay(s, m), p = t.subtract(f, h);
							u = te.fromEpochNsDiff(l, h).round(p, a).addToEpochNs(h);
						} else {
							var D = RoundISODateTime(c, r, o, a), g = GetOffsetNanosecondsFor(s, l);
							u = InterpretISODateTimeOffset(D.isoDate, D.time, "option", g, s, "compatible", "prefer", !1);
						}
						return CreateTemporalZonedDateTime(u, s, GetSlot(this, T));
					}
				},
				{
					key: "equals",
					value: function equals(e) {
						CheckReceiver(this, IsTemporalZonedDateTime);
						var n = ToTemporalZonedDateTime(e), r = GetSlot(this, v), a = GetSlot(n, v);
						return !!t.equal(t.BigInt(r), t.BigInt(a)) && !!TimeZoneEquals(GetSlot(this, _), GetSlot(n, _)) && CalendarEquals(GetSlot(this, T), GetSlot(n, T));
					}
				},
				{
					key: "toString",
					value: function toString() {
						var e = arguments.length > 0 && void 0 !== arguments[0] ? arguments[0] : void 0;
						CheckReceiver(this, IsTemporalZonedDateTime);
						var t = GetOptionsObject(e), n = GetTemporalShowCalendarNameOption(t), r = GetTemporalFractionalSecondDigitsOption(t), a = function GetTemporalShowOffsetOption(e) {
							return GetOption(e, "offset", ["auto", "never"], "auto");
						}(t), o = GetRoundingModeOption(t, "trunc"), i = GetTemporalUnitValuedOption(t, "smallestUnit", "time", void 0);
						if ("hour" === i) throw new RangeError("smallestUnit must be a time unit other than \"hour\"");
						var u = function GetTemporalShowTimeZoneNameOption(e) {
							return GetOption(e, "timeZoneName", [
								"auto",
								"never",
								"critical"
							], "auto");
						}(t), s = ToSecondsStringPrecisionRecord(i, r);
						return TemporalZonedDateTimeToString(this, s.precision, n, u, a, {
							unit: s.unit,
							increment: s.increment,
							roundingMode: o
						});
					}
				},
				{
					key: "toLocaleString",
					value: function toLocaleString() {
						var e = arguments.length > 0 && void 0 !== arguments[0] ? arguments[0] : void 0, t = arguments.length > 1 && void 0 !== arguments[1] ? arguments[1] : void 0;
						CheckReceiver(this, IsTemporalZonedDateTime);
						var n = GetOptionsObject(t), r = Object.create(null);
						if (function CopyDataProperties(e, t, n, r) {
							if (null != t) for (var a = Reflect.ownKeys(t), o = function _loop() {
								var o = a[i];
								if (n.some((function(e) {
									return Object.is(e, o);
								}))) return "continue";
								if (Object.prototype.propertyIsEnumerable.call(t, o)) {
									var u = t[o];
									if (r && r.some((function(e) {
										return Object.is(e, u);
									}))) return "continue";
									e[o] = u;
								}
							}, i = 0; i < a.length; i++) o();
						}(r, n, ["timeZone"]), void 0 !== n.timeZone) throw new TypeError("ZonedDateTime toLocaleString does not accept a timeZone option");
						if (void 0 === r.year && void 0 === r.month && void 0 === r.day && void 0 === r.era && void 0 === r.weekday && void 0 === r.dateStyle && void 0 === r.hour && void 0 === r.minute && void 0 === r.second && void 0 === r.fractionalSecondDigits && void 0 === r.timeStyle && void 0 === r.dayPeriod && void 0 === r.timeZoneName && (r.timeZoneName = "short"), r.timeZone = GetSlot(this, _), IsOffsetTimeZoneIdentifier(r.timeZone)) throw new RangeError("toLocaleString does not currently support offset time zones");
						var a = new Lt(e, r), o = en.call(a).calendar, i = GetSlot(this, T);
						if ("iso8601" !== i && "iso8601" !== o && !CalendarEquals(o, i)) throw new RangeError("cannot format ZonedDateTime with calendar ".concat(i) + " in locale with calendar ".concat(o));
						return a.format(CreateTemporalInstant(GetSlot(this, v)));
					}
				},
				{
					key: "toJSON",
					value: function toJSON() {
						return CheckReceiver(this, IsTemporalZonedDateTime), TemporalZonedDateTimeToString(this, "auto");
					}
				},
				{
					key: "valueOf",
					value: function valueOf() {
						ValueOfThrows("ZonedDateTime");
					}
				},
				{
					key: "startOfDay",
					value: function startOfDay() {
						CheckReceiver(this, IsTemporalZonedDateTime);
						var e = GetSlot(this, _);
						return CreateTemporalZonedDateTime(GetStartOfDay(e, dateTime(this).isoDate), e, GetSlot(this, T));
					}
				},
				{
					key: "getTimeZoneTransition",
					value: function getTimeZoneTransition(e) {
						CheckReceiver(this, IsTemporalZonedDateTime);
						var t = GetSlot(this, _);
						if (void 0 === e) throw new TypeError("options parameter is required");
						var n = function GetDirectionOption(e) {
							return GetOption(e, "direction", ["next", "previous"], We);
						}("string" == typeof e ? CreateOnePropObject("direction", e) : GetOptionsObject(e));
						if (void 0 === n) throw new TypeError("direction option is required");
						if (IsOffsetTimeZoneIdentifier(t) || "UTC" === t) return null;
						var r = GetSlot(this, v), a = "next" === n ? GetNamedTimeZoneNextTransition(t, r) : GetNamedTimeZonePreviousTransition(t, r);
						return null === a ? null : CreateTemporalZonedDateTime(a, t, GetSlot(this, T));
					}
				},
				{
					key: "toInstant",
					value: function toInstant() {
						return CheckReceiver(this, IsTemporalZonedDateTime), CreateTemporalInstant(GetSlot(this, v));
					}
				},
				{
					key: "toPlainDate",
					value: function toPlainDate() {
						return CheckReceiver(this, IsTemporalZonedDateTime), CreateTemporalDate(dateTime(this).isoDate, GetSlot(this, T));
					}
				},
				{
					key: "toPlainTime",
					value: function toPlainTime() {
						return CheckReceiver(this, IsTemporalZonedDateTime), CreateTemporalTime(dateTime(this).time);
					}
				},
				{
					key: "toPlainDateTime",
					value: function toPlainDateTime() {
						return CheckReceiver(this, IsTemporalZonedDateTime), CreateTemporalDateTime(dateTime(this), GetSlot(this, T));
					}
				}
			], [{
				key: "from",
				value: function from(e) {
					return ToTemporalZonedDateTime(e, arguments.length > 1 && void 0 !== arguments[1] ? arguments[1] : void 0);
				}
			}, {
				key: "compare",
				value: function compare(e, n) {
					var r = ToTemporalZonedDateTime(e), a = ToTemporalZonedDateTime(n), o = GetSlot(r, v), i = GetSlot(a, v);
					return t.lessThan(t.BigInt(o), t.BigInt(i)) ? -1 : t.greaterThan(t.BigInt(o), t.BigInt(i)) ? 1 : 0;
				}
			}]), ZonedDateTime;
		}();
		function dateTime(e) {
			return GetISODateTimeFor(GetSlot(e, _), GetSlot(e, v));
		}
		function getCalendarProperty(e, t) {
			CheckReceiver(e, IsTemporalZonedDateTime);
			var n = dateTime(e).isoDate;
			return calendarImplForObj(e).isoToDate(n, _defineProperty({}, t, !0))[t];
		}
		function getTimeProperty(e, t) {
			return CheckReceiver(e, IsTemporalZonedDateTime), dateTime(e).time[t];
		}
		MakeIntrinsicClass(tn, "Temporal.ZonedDateTime");
		for (var nn = Object.freeze({
			__proto__: null,
			Duration: $t,
			Instant: Wt,
			Now: Kt,
			PlainDate: zt,
			PlainDateTime: qt,
			PlainMonthDay: Vt,
			PlainTime: Xt,
			PlainYearMonth: Qt,
			ZonedDateTime: tn
		}), rn = function() {
			function LegacyDateImpl() {
				_classCallCheck(this, LegacyDateImpl);
			}
			return _createClass(LegacyDateImpl, [{
				key: "toTemporalInstant",
				value: function toTemporalInstant() {
					return CreateTemporalInstant(epochMsToNs(Date.prototype.valueOf.call(this)));
				}
			}]), LegacyDateImpl;
		}().prototype.toTemporalInstant, an = 0, on = [
			Wt,
			zt,
			qt,
			$t,
			Vt,
			Xt,
			Qt,
			tn
		]; an < on.length; an++) {
			var un = on[an], sn = Object.getOwnPropertyDescriptor(un, "prototype");
			(sn.configurable || sn.enumerable || sn.writable) && (sn.configurable = !1, sn.enumerable = !1, sn.writable = !1, Object.defineProperty(un, "prototype", sn));
		}
		e.Intl = Ht, e.Temporal = nn, e.toTemporalInstant = rn;
	}));
})))();
/** Inclusive lower epoch-millisecond bound of a four-digit-year RFC 3339 UTC instant. */
var MIN_FOUR_DIGIT_YEAR_MS = Date.parse("0001-01-01T00:00:00.000Z");
/** Inclusive upper epoch-millisecond bound of a four-digit-year RFC 3339 UTC instant. */
var MAX_FOUR_DIGIT_YEAR_MS = Date.parse("9999-12-31T23:59:59.999Z");
/** Canonical four-digit-year RFC 3339 UTC instant with mandatory milliseconds. */
var UTC_INSTANT = /^(?!0000)\d{4}-(?:0[1-9]|1[0-2])-(?:0[1-9]|[12]\d|3[01])T(?:[01]\d|2[0-3]):[0-5]\d:[0-5]\d\.\d{3}Z$/;
/** RFC 3339 instant with mandatory date, time, and explicit zone; fraction is optional. */
var OFFSET_INSTANT = new RegExp(String.raw`^(?<year>\d{4})-(?<month>\d{2})-(?<day>\d{2})` + String.raw`T(?<hour>\d{2}):(?<minute>\d{2}):(?<second>\d{2})` + String.raw`(?:\.(?<fraction>\d{1,3}))?(?<zone>Z|(?<sign>[+-])` + String.raw`(?<offsetHour>\d{2}):(?<offsetMinute>\d{2}))$`);
/** Four-digit ISO calendar date. */
var LOCAL_DATE = /^(?<year>\d{4})-(?<month>\d{2})-(?<day>\d{2})$/;
/** Local wall-clock time with optional one-to-three digit fractional seconds. */
var LOCAL_TIME = /^(?<hour>\d{2}):(?<minute>\d{2}):(?<second>\d{2})(?:\.(?<fraction>\d{1,3}))?$/;
/** Strict browser-zone profile: UTC or an IANA Area/Location-style identifier. */
var IANA_TIME_ZONE = /^[A-Za-z][A-Za-z0-9_+.-]*(?:\/[A-Za-z0-9_+.-]+)+$/;
/** Reject with one stable reason. */
function rejected(reason) {
	return Object.freeze({
		kind: "rejected",
		reason
	});
}
/** Read one required named regular-expression group as a number. */
function groupNumber(groups, name) {
	const value = groups[name];
	/* v8 ignore next -- a successful fixed regex always provides every requested group. */
	if (value === void 0) throw new TypeError(`missing required regex group ${name}`);
	return Number(value);
}
/** Normalize an optional one-to-three digit fractional second to milliseconds. */
function fractionalMilliseconds(value) {
	return value === void 0 ? 0 : Number(value.padEnd(3, "0"));
}
/** Whether an integral epoch is inside the four-digit-year range. */
function inFourDigitYearRange(epoch) {
	return Number.isSafeInteger(epoch) && epoch >= MIN_FOUR_DIGIT_YEAR_MS && epoch <= MAX_FOUR_DIGIT_YEAR_MS;
}
/**
* Build one plain date-time while refusing a date the calendar does not have.
*
* Every field is already range-checked by the caller, so the only refusal left
* is a non-existent calendar date such as February 30.
* @param time - Calendar fields with every numeric field in range.
* @returns The plain date-time, or `undefined` when the date does not exist.
*/
function plainDateTime(time) {
	try {
		return import_index_umd.Temporal.PlainDateTime.from(time, { overflow: "reject" });
	} catch (error) {
		/* v8 ignore next -- a rejected overflow answers a RangeError, so the false path is unreachable. */
		if (error instanceof RangeError) return void 0;
		/* v8 ignore next -- reached only when Temporal throws something other than a RangeError. */
		throw error;
	}
}
/**
* Read one local calendar selector strictly, without consulting a process zone.
*
* The date and time texts are matched separately, so a malformed spelling, a
* non-existent calendar date such as February 30, and an out-of-range clock
* field answer distinct reasons.
* @param date - Candidate `YYYY-MM-DD` date text.
* @param time - Candidate `HH:mm:ss` time text with optional 1-3 fractional digits.
* @returns The parsed calendar fields, or the reason they are unusable.
*/
function parseLocalCalendar(date, time) {
	const dateMatch = LOCAL_DATE.exec(date);
	const timeMatch = LOCAL_TIME.exec(time);
	const dateGroups = dateMatch?.groups;
	const timeGroups = timeMatch?.groups;
	if (dateGroups === void 0 || timeGroups === void 0) return rejected("malformed");
	const parts = {
		year: groupNumber(dateGroups, "year"),
		month: groupNumber(dateGroups, "month"),
		day: groupNumber(dateGroups, "day"),
		hour: groupNumber(timeGroups, "hour"),
		minute: groupNumber(timeGroups, "minute"),
		second: groupNumber(timeGroups, "second"),
		millisecond: fractionalMilliseconds(timeGroups["fraction"])
	};
	if (parts.year === 0 || parts.hour > 23 || parts.minute > 59 || parts.second > 59) return rejected("out_of_range");
	if (plainDateTime(parts) === void 0) return rejected("not_a_calendar_date");
	return Object.freeze({
		kind: "accepted",
		time: parts
	});
}
/**
* Parse one RFC 3339 instant whose numeric offset is part of the input.
*
* A bare `Z` and an explicit numeric offset are both accepted, and the offset is
* subtracted from the local wall-clock value. A negative zero offset, an offset
* whose hour or minute is out of range, and a non-existent calendar date are refused.
* @param value - Candidate instant text.
* @returns The resolved epoch milliseconds, or the reason the text is unusable.
*/
function parseOffsetInstant(value) {
	const groups = OFFSET_INSTANT.exec(value)?.groups;
	if (groups === void 0) return rejected("not_rfc3339");
	const parts = {
		year: groupNumber(groups, "year"),
		month: groupNumber(groups, "month"),
		day: groupNumber(groups, "day"),
		hour: groupNumber(groups, "hour"),
		minute: groupNumber(groups, "minute"),
		second: groupNumber(groups, "second"),
		millisecond: fractionalMilliseconds(groups["fraction"])
	};
	if (parts.year === 0 || parts.hour > 23 || parts.minute > 59 || parts.second > 59) return rejected("out_of_range");
	const local = plainDateTime(parts);
	if (local === void 0) return rejected("not_a_calendar_date");
	const localEpoch = local.toZonedDateTime("UTC").epochMilliseconds;
	if (groups["zone"] === "Z") return Object.freeze({
		kind: "accepted",
		epoch: localEpoch
	});
	const offsetHour = groupNumber(groups, "offsetHour");
	const offsetMinute = groupNumber(groups, "offsetMinute");
	if (offsetHour > 23 || offsetMinute > 59 || groups["sign"] === "-" && offsetHour === 0 && offsetMinute === 0) return rejected("invalid_numeric_offset");
	const direction = groups["sign"] === "+" ? 1 : -1;
	return Object.freeze({
		kind: "accepted",
		epoch: localEpoch - direction * (offsetHour * 60 + offsetMinute) * 6e4
	});
}
/**
* Validate one canonical four-digit-year RFC 3339 UTC instant.
*
* The accepted profile carries exactly three fractional digits and a `Z`, and
* every year from 0001 through 9999 whose calendar date exists is representable.
* @param value - Untrusted candidate instant.
* @returns The epoch milliseconds, or the reason the text is not the canonical profile.
*/
function fourDigitYearEpoch(value) {
	if (!UTC_INSTANT.test(value)) return rejected("not_rfc3339");
	const epoch = Date.parse(value);
	if (!Number.isFinite(epoch) || !inFourDigitYearRange(epoch) || new Date(epoch).toISOString() !== value) return rejected("not_a_calendar_date");
	return Object.freeze({
		kind: "accepted",
		epoch
	});
}
/**
* Whether an epoch is representable as a canonical four-digit-year RFC 3339 UTC instant.
*
* Callers that only need the bound use this instead of re-deriving it from the
* two constants, so the range has one owner.
* @param epoch - Candidate epoch milliseconds.
* @returns Whether the epoch is a safe integer inside the four-digit-year range.
*/
function isFourDigitYearInstant(epoch) {
	return inFourDigitYearRange(epoch);
}
/**
* Format one epoch as the canonical four-digit-year RFC 3339 UTC instant.
*
* The bound check runs first, so a caller that also compares the result with a
* decision time never formats an unrepresentable instant.
* @param epoch - Candidate epoch milliseconds; a non-integral value is unrepresentable.
* @returns The canonical instant text, or `undefined` when the epoch is unrepresentable.
*/
function formatFourDigitYearInstant(epoch) {
	if (!inFourDigitYearRange(epoch)) return void 0;
	const instant = new Date(epoch).toISOString();
	/* v8 ignore next -- an in-range integral Date always formats as the canonical UTC profile. */
	if (!UTC_INSTANT.test(instant)) return void 0;
	return instant;
}
/**
* Validate and canonicalize one raw IANA zone selector.
*
* A zone identity is stored on durable records and resolved again by another
* process, so an alias is answered by its platform-canonical name. Abbreviations,
* numeric offsets, single-segment names, and unknown names are refused.
* @param value - Candidate `UTC` or IANA Area/Location name.
* @returns The canonical zone, or the reason the name is unusable.
*/
function canonicalizeTimeZone(value) {
	if (value.length === 0) return rejected("blank");
	if (value.trim() !== value) return rejected("padded");
	if (value !== "UTC" && !IANA_TIME_ZONE.test(value)) return rejected("not_area_location");
	let canonical;
	try {
		canonical = new Intl.DateTimeFormat("en-US", { timeZone: value }).resolvedOptions().timeZone;
	} catch (error) {
		return Object.freeze({
			kind: "rejected",
			reason: "unsupported",
			cause: error
		});
	}
	/* v8 ignore next -- Intl answers UTC or a canonical IANA Area/Location for every accepted name. */
	if (canonical !== "UTC" && !IANA_TIME_ZONE.test(canonical)) return rejected("not_canonical_shape");
	return Object.freeze({
		kind: "accepted",
		timeZone: canonical
	});
}
/**
* Resolve one local wall-clock value in an explicit zone.
*
* A value inside a forward transition's gap does not exist, so it answers
* `undefined`; a value inside an overlap resolves to the earlier instant, which
* is the same choice the maintained `Temporal` implementation makes.
* @param time - Exact calendar fields of a real date, or an already-built plain date-time.
* @param timeZone - Already-canonical `UTC` or IANA zone.
* @returns The resolved epoch milliseconds, or `undefined` for a nonexistent wall-clock time.
* @throws RangeError when `timeZone` is not a known zone or the calendar value does not exist.
*/
function resolveLocalInstant(time, timeZone) {
	const local = time instanceof import_index_umd.Temporal.PlainDateTime ? time : import_index_umd.Temporal.PlainDateTime.from(time, { overflow: "reject" });
	const zoned = local.toZonedDateTime(timeZone, { disambiguation: "earlier" });
	return zoned.toPlainDateTime().equals(local) ? zoned.epochMilliseconds : void 0;
}
// ../dsh-rust-port-checks/ui1-tmp/build-check/util-time/duration.js
/**
* One span of time, held as a count of milliseconds and split into the whole
* parts a reading is written in.
*
* A class rather than a branded number: arithmetic on two branded numbers
* answers an unbranded `number`, so a brand cannot stop seconds and
* milliseconds from being added, while an instance can. The published surface
* is the set the migrated consumers call; a further member lands with the caller
* that needs it.
* @module @deepseek-ai/dsh-util-time
*/
var MS_PER_SECOND = 1e3;
var SECONDS_PER_DAY = 86400;
var SECONDS_PER_HOUR = 3600;
var SECONDS_PER_MINUTE = 60;
/**
* Largest millisecond count a span holds.
*
* Every integer up to this bound is exactly representable, which is what makes
* the whole-part split exact; beyond it the parts a reader gets back would not
* add up to the span.
*/
var MAX_SPAN_MS = Number.MAX_SAFE_INTEGER;
/**
* One span of time in milliseconds.
*
* Instances are frozen, so a span cannot drift after it is built. A span is
* signed: a negative count builds, because the clock difference that produced it
* is real, but `decompose()` refuses it because a negative interval has no single
* whole-part split. A caller that reports parts therefore decides its own policy
* first, and the elapsed reading clamps a backward clock reading to zero before
* it builds the span. A span is bounded by the exactly representable millisecond
* range, which is wider than any interval this harness schedules, and it carries
* no calendar meaning: a month is not a fixed count of milliseconds.
*/
var Duration = class Duration {
	span;
	constructor(milliseconds) {
		this.span = milliseconds;
		Object.freeze(this);
	}
	/**
	* Build one span from a millisecond count.
	* A negative count is accepted, so a caller can hold a backward clock difference;
	* such a span cannot be decomposed, and the caller states its own sign policy.
	* @param milliseconds - Signed count within the exactly representable range (about 285,000 years); fractions are kept.
	* @returns The span.
	* @throws TypeError when the count is not finite, or exceeds the exactly representable millisecond range.
	*/
	static fromMilliseconds(milliseconds) {
		if (!Number.isFinite(milliseconds)) throw new TypeError(`duration milliseconds must be finite, got ${String(milliseconds)}`);
		if (Math.abs(milliseconds) > MAX_SPAN_MS) throw new TypeError(`duration milliseconds must not exceed ${MAX_SPAN_MS} so its parts stay exact, got ${String(milliseconds)}`);
		return new Duration(milliseconds);
	}
	/**
	* Split the span into whole days, hours, minutes, seconds, and the remaining
	* fraction of a second. Days, hours, minutes, and seconds are floored; the
	* millisecond part keeps the fraction below one second. Every span this class
	* accepts is inside the exactly representable millisecond range, so the parts
	* add back up to the span.
	* @returns The frozen whole parts.
	* @throws RangeError when the span is negative, because a negative interval
	* has no single whole-part decomposition: the caller owns that policy.
	*/
	decompose() {
		if (this.span < 0) throw new RangeError("a negative duration has no whole-part decomposition");
		let seconds = Math.floor(this.span / MS_PER_SECOND);
		const days = Math.floor(seconds / SECONDS_PER_DAY);
		seconds %= SECONDS_PER_DAY;
		const hours = Math.floor(seconds / SECONDS_PER_HOUR);
		seconds %= SECONDS_PER_HOUR;
		const minutes = Math.floor(seconds / SECONDS_PER_MINUTE);
		seconds %= SECONDS_PER_MINUTE;
		return Object.freeze({
			days,
			hours,
			minutes,
			seconds,
			milliseconds: this.span - Math.floor(this.span / MS_PER_SECOND) * MS_PER_SECOND
		});
	}
};
// ../dsh-rust-port-checks/ui1-tmp/build-check/util-time/recurrence.js
/** Bounded calendar recurrence shared by consumers of Cron and RRULE. */
/** Internal validation failure, contained by the public parsers. */
var RecurrenceInputError = class extends Error {
	reason;
	constructor(reason, message, options) {
		super(message, options);
		this.reason = reason;
	}
};
/**
* Contain recurrence validation failures while preserving unexpected implementation errors.
* @param parse - Synchronous rule constructor whose input failures use RecurrenceInputError.
* @returns The parsed value or its validation refusal.
*/
function parseRecurrence(parse) {
	try {
		return {
			kind: "accepted",
			rule: parse()
		};
	} catch (error) {
		if (!(error instanceof RecurrenceInputError)) throw error;
		return {
			kind: "rejected",
			reason: error.reason,
			detail: error.message,
			...error.cause === void 0 ? {} : { cause: error.cause }
		};
	}
}
/**
* Validate the explicit decision and its committed lower bound before calendar arithmetic.
* @param scheduledAt - Committed canonical four-digit-year UTC occurrence with milliseconds.
* @param acceptedAt - Explicit epoch milliseconds of the delivery decision.
* @returns The committed epoch, or throws RangeError for an invalid decision.
*/
function recurrenceDecision(scheduledAt, acceptedAt) {
	const savedTarget = fourDigitYearEpoch(scheduledAt);
	if (!isFourDigitYearInstant(acceptedAt) || savedTarget.kind === "rejected" || acceptedAt < savedTarget.epoch) throw new RangeError("Recurrence decision must be representable and at or after its committed target");
	return savedTarget.epoch;
}
/** Project an explicit instant into a calendar date in the rule's zone. */
function localDate(epoch, timeZone) {
	return import_index_umd.Temporal.Instant.fromEpochMilliseconds(epoch).toZonedDateTimeISO(timeZone).toPlainDate();
}
var CRON_FIELDS = [
	{
		name: "minute",
		min: 0,
		max: 59,
		canonicalMax: 59
	},
	{
		name: "hour",
		min: 0,
		max: 23,
		canonicalMax: 23
	},
	{
		name: "day-of-month",
		min: 1,
		max: 31,
		canonicalMax: 31
	},
	{
		name: "month",
		min: 1,
		max: 12,
		canonicalMax: 12
	},
	{
		name: "day-of-week",
		min: 0,
		max: 7,
		canonicalMax: 6
	}
];
/** Build the stable diagnostic for one malformed cron field element. */
function invalidCronField(spec, element) {
	return new RecurrenceInputError("syntax", `cron.expression ${spec.name} field element ${JSON.stringify(element)} must be *, a value, a-b, */n, a-b/n, or a comma-separated list of those.`);
}
/** Read one in-range cron field value. */
function cronFieldValue(text, spec) {
	const value = Number(text);
	if (!Number.isSafeInteger(value) || value < spec.min || value > spec.max) throw new RecurrenceInputError("syntax", `cron.expression ${spec.name} field value ${text} is outside ${spec.min}-${spec.max}.`);
	return value;
}
/** Read one positive cron field step. */
function cronFieldStep(text, spec) {
	const step = Number(text);
	if (!Number.isSafeInteger(step) || step < 1) throw new RecurrenceInputError("syntax", `cron.expression ${spec.name} field step must be a positive integer.`);
	return step;
}
/** Expand one comma-separated cron field into its matched value set. */
function cronFieldValues(raw, spec) {
	const matched = /* @__PURE__ */ new Set();
	for (const element of raw.split(",")) {
		if (element.length === 0) throw new RecurrenceInputError("syntax", `cron.expression ${spec.name} field must not contain an empty list element.`);
		if (element === "*") {
			for (let value = spec.min; value <= spec.max; value += 1) matched.add(value);
			continue;
		}
		if (element.startsWith("*")) {
			const groups = /^\*\/(?<step>\d+)$/.exec(element)?.groups;
			if (groups === void 0) throw invalidCronField(spec, element);
			const stepText = groups["step"];
			/* v8 ignore next -- a successful fixed regex always provides the step group. */
			if (stepText === void 0) throw invalidCronField(spec, element);
			const step = cronFieldStep(stepText, spec);
			for (let value = spec.min; value <= spec.max; value += step) matched.add(value);
			continue;
		}
		const groups = /^(?<start>\d+)(?:-(?<end>\d+))?(?:\/(?<step>\d+))?$/.exec(element)?.groups;
		if (groups === void 0) throw invalidCronField(spec, element);
		const startText = groups["start"];
		/* v8 ignore next -- a successful fixed regex always provides the start group. */
		if (startText === void 0) throw invalidCronField(spec, element);
		const start = cronFieldValue(startText, spec);
		const end = groups["end"];
		const stepText = groups["step"];
		if (end === void 0) {
			if (stepText !== void 0) throw invalidCronField(spec, element);
			matched.add(start);
			continue;
		}
		const last = cronFieldValue(end, spec);
		if (start > last) throw new RecurrenceInputError("syntax", `cron.expression ${spec.name} field range ${start}-${last} is inverted.`);
		const step = stepText === void 0 ? 1 : cronFieldStep(stepText, spec);
		for (let value = start; value <= last; value += step) matched.add(value);
	}
	const values = /* @__PURE__ */ new Set();
	for (const value of matched) values.add(spec.canonicalMax !== spec.max && value === spec.max ? spec.min : value);
	return [...values].sort((left, right) => left - right);
}
/**
* Read one value the encoder already proved present.
* @param values - matched value set the parser always fills.
* @param index - index the caller derived from that set.
* @returns the value at that index.
*/
function cronFieldValueAt(values, index) {
	const value = values[index];
	/* v8 ignore next -- a parsed cron field always matches at least one value. */
	if (value === void 0) throw new Error("cron field encoding requires a non-empty value set");
	return value;
}
/** Encode one matched value set as the shortest equivalent comma-separated cron field.
* @param values - Matched values in ascending order.
* @returns Field text that re-parses to exactly `values`, never spelled with a leading `*`.
*/
function encodeCronField(values) {
	const first = cronFieldValueAt(values, 0);
	if (values.length === 1) return String(first);
	const last = cronFieldValueAt(values, values.length - 1);
	const step = cronFieldValueAt(values, 1) - first;
	let uniform = true;
	for (let index = 2; index < values.length; index += 1) if (cronFieldValueAt(values, index) - cronFieldValueAt(values, index - 1) !== step) {
		uniform = false;
		break;
	}
	if (uniform) {
		if (step === 1) return `${first}-${last}`;
		return `${first}-${last}/${step}`;
	}
	const parts = [];
	let runStart = first;
	for (let index = 1; index < values.length; index += 1) {
		const current = cronFieldValueAt(values, index);
		const previous = cronFieldValueAt(values, index - 1);
		if (current === previous + 1) continue;
		parts.push(runStart === previous ? String(runStart) : `${runStart}-${previous}`);
		runStart = current;
	}
	const final = cronFieldValueAt(values, values.length - 1);
	parts.push(runStart === final ? String(runStart) : `${runStart}-${final}`);
	return parts.join(",");
}
/**
* One uniform walk from a field's minimum, folded exactly as a parsed field folds.
* @param spec - Field range and canonical maximum.
* @param step - Positive step of the walk.
* @returns Ascending values `step` produces from the minimum.
*/
function starWalk(spec, step) {
	const walked = /* @__PURE__ */ new Set();
	for (let value = spec.min; value <= spec.max; value += step) walked.add(spec.canonicalMax !== spec.max && value === spec.max ? spec.min : value);
	return [...walked].sort((left, right) => left - right);
}
/**
* Canonical spelling of a field whose text started with `*`.
*
* Only a `*`-prefixed spelling keeps the star flag, and only the bare star or a star-step
* (a `*` followed by `/n`) admits a leading `*`, so the encoding is the bare star for every
* value, otherwise the widest star-step walk plus any remaining values as a list.
* Re-parsing therefore reproduces both the star flag and the matched set, which is what
* keeps day-of-month/day-of-week AND/OR selection stable across a stored canonical
* expression.
* @param values - Matched values in ascending order.
* @param spec - Field range and canonical maximum.
* @returns Canonical field text that starts with `*`.
*/
function encodeStarCronField(values, spec) {
	if (values.length === spec.canonicalMax - spec.min + 1) return "*";
	const present = new Set(values);
	let bestStep;
	let bestWalk = [];
	for (let step = 1; step <= spec.max - spec.min + 1; step += 1) {
		const walk = starWalk(spec, step);
		if (walk.length > bestWalk.length && walk.every((value) => present.has(value))) {
			bestStep = step;
			bestWalk = walk;
		}
	}
	/* v8 ignore next -- the widest step yields the single minimum, which every `*`-led field matches. */
	if (bestStep === void 0) throw new RecurrenceInputError("syntax", `${spec.name} cannot keep a leading \`*\`.`);
	const walked = new Set(bestWalk);
	const remaining = values.filter((value) => !walked.has(value));
	const walkText = `*/${bestStep}`;
	return remaining.length === 0 ? walkText : `${walkText},${encodeCronField(remaining)}`;
}
/**
* Parse one cron field into its matched values, canonical spelling, and star flag.
*
* The star flag tests the field text's first character, which is how Vixie sets
* `DOM_STAR`/`DOW_STAR`: a stepped star (`*` followed by `/2`) is a star although
* it matches half the range, while an explicit full range such as `1-31` is
* restricted. Canonicalization preserves the flag: a `*`-led field keeps a `*`-led
* spelling, and a field that did not start with `*` is never spelled as a star-step.
*/
function parseCronField(raw, spec) {
	const values = cronFieldValues(raw, spec);
	const star = raw.startsWith("*");
	return Object.freeze({
		values: Object.freeze(values),
		canonical: star ? encodeStarCronField(values, spec) : encodeCronField(values),
		star
	});
}
/** Parse and canonicalize one strict five-field cron expression. */
function parseCronExpression(expression) {
	if (typeof expression !== "string" || expression.length === 0 || expression.trim() !== expression) throw new RecurrenceInputError("syntax", "cron.expression must be a non-empty trimmed string.");
	const fields = expression.split(/\s+/);
	if (fields.length !== 5) throw new RecurrenceInputError("syntax", "cron.expression must contain exactly five whitespace-separated fields: minute hour day-of-month month day-of-week.");
	const [minute, hour, dayOfMonth, month, dayOfWeek] = fields.map((field, index) => {
		const fieldSpec = CRON_FIELDS[index];
		/* v8 ignore next -- the five-field split bounds this index. */
		if (fieldSpec === void 0) throw new Error("cron field specification is missing");
		return parseCronField(field, fieldSpec);
	});
	return Object.freeze({
		expression: [
			minute,
			hour,
			dayOfMonth,
			month,
			dayOfWeek
		].map((field) => field.canonical).join(" "),
		minutes: minute.values,
		hours: hour.values,
		daysOfMonth: dayOfMonth.values,
		months: month.values,
		daysOfWeek: dayOfWeek.values,
		dayOfMonthStar: dayOfMonth.star,
		dayOfWeekStar: dayOfWeek.star
	});
}
/**
* Build the local-date predicate of one parsed cron rule under Vixie day-of-month/day-of-week semantics.
*
* The star flag selects the branch only; it never excuses a field's matched values.
* When either field text starts with `*`, a local date must satisfy BOTH fields, so a
* stepped star such as `*` followed by `/2` still restricts the dates it matches. A bare
* `*` matches every value, which makes that field's match always true and degrades the
* AND to the other field, exactly like Vixie's `DOM_STAR`/`DOW_STAR` test. Only when
* neither field text starts with `*` does either field matching suffice.
* @param parsed - Parsed cron rule with canonical field text and matched values.
* @returns Whether one local date matches the rule.
*/
function cronDateMatch(parsed) {
	const months = new Set(parsed.months);
	const daysOfMonth = new Set(parsed.daysOfMonth);
	const daysOfWeek = new Set(parsed.daysOfWeek);
	const dayOfMonthRestricted = !parsed.dayOfMonthStar;
	const dayOfWeekRestricted = !parsed.dayOfWeekStar;
	return (date) => {
		/* v8 ignore next -- both callers pre-filter by month before matching a date. */
		if (!months.has(date.month)) return false;
		const dayOfMonth = daysOfMonth.has(date.day);
		const dayOfWeek = daysOfWeek.has(date.dayOfWeek % 7);
		if (dayOfMonthRestricted && dayOfWeekRestricted) return dayOfMonth || dayOfWeek;
		return dayOfMonth && dayOfWeek;
	};
}
/** Enumerate local minutes of day without constructing unvisited calendar values. */
function* cronTimes(parsed, reverse = false) {
	const hours = reverse ? parsed.hours.toReversed() : parsed.hours;
	const minutes = reverse ? parsed.minutes.toReversed() : parsed.minutes;
	for (const hour of hours) for (const minute of minutes) yield hour * 60 + minute;
}
/**
* Find the first strictly future cron occurrence without leaving the four-digit UTC year range.
*
* The walk stops at {@link CRON_SEARCH_HORIZON_YEARS} past the floor date when that
* horizon precedes the four-digit ceiling: a rule with no match inside the horizon
* never matches, so its search resolves to exhaustion instead of scanning to the ceiling.
* @param parsed - Parsed cron rule.
* @param timeZone - Explicit zone interpreting its local date and time.
* @param floor - Instant every returned target must exceed.
* @returns The first matching target, or exhaustion as undefined.
*/
function nextCronTarget(parsed, timeZone, floor) {
	const matches = cronDateMatch(parsed);
	const months = new Set(parsed.months);
	const localFloor = import_index_umd.Temporal.Instant.fromEpochMilliseconds(floor).toZonedDateTimeISO(timeZone);
	const firstDate = localFloor.toPlainDate();
	let date = firstDate;
	const floorMinute = localFloor.hour * 60 + localFloor.minute;
	const ceiling = localDate(MAX_FOUR_DIGIT_YEAR_MS, "UTC").add({ days: 1 });
	const horizon = date.add({ years: 400 });
	const lastDate = import_index_umd.Temporal.PlainDate.compare(horizon, ceiling) < 0 ? horizon : ceiling;
	while (import_index_umd.Temporal.PlainDate.compare(date, lastDate) <= 0) {
		if (!months.has(date.month)) {
			date = date.add({ months: 1 }).with({ day: 1 });
			continue;
		}
		if (matches(date)) for (const minute of cronTimes(parsed)) {
			if (date.equals(firstDate) && minute < floorMinute) continue;
			const target = resolveLocalInstant(date.toPlainDateTime({
				hour: Math.floor(minute / 60),
				minute: minute % 60
			}), timeZone);
			if (target === void 0) continue;
			if (target > MAX_FOUR_DIGIT_YEAR_MS) return void 0;
			if (target >= MIN_FOUR_DIGIT_YEAR_MS && target > floor) return new Date(target).toISOString();
		}
		date = date.add({ days: 1 });
	}
}
/**
* Find the latest matching cron occurrence at or before a decision without leaving the committed floor.
*
* The walk stops at {@link CRON_SEARCH_HORIZON_YEARS} before the decision date when that
* horizon follows the four-digit floor, which is the local date holding that floor instant
* in the rule's own zone: a rule with no match inside the horizon keeps the committed target
* instead of scanning back to the floor, and a candidate before the floor instant is skipped.
* @param parsed - Parsed cron rule.
* @param timeZone - Explicit zone interpreting its local date and time.
* @param decision - Wall-clock decision time in epoch milliseconds.
* @param savedTarget - Committed target that stays due even when current zone data resolves past it.
* @returns The latest due occurrence, or the committed target when no local occurrence is representable.
*/
function latestCronOccurrence(parsed, timeZone, decision, savedTarget) {
	const matches = cronDateMatch(parsed);
	const months = new Set(parsed.months);
	let date = localDate(decision, "UTC").add({ days: 1 });
	const floorDate = localDate(MIN_FOUR_DIGIT_YEAR_MS, timeZone);
	const horizon = date.subtract({ years: 400 });
	const firstDate = import_index_umd.Temporal.PlainDate.compare(horizon, floorDate) > 0 ? horizon : floorDate;
	while (import_index_umd.Temporal.PlainDate.compare(date, firstDate) >= 0) {
		if (!months.has(date.month)) {
			date = date.with({ day: 1 }).subtract({ days: 1 });
			continue;
		}
		if (matches(date)) {
			let earliest;
			for (const minute of cronTimes(parsed)) {
				earliest = resolveLocalInstant(date.toPlainDateTime({
					hour: Math.floor(minute / 60),
					minute: minute % 60
				}), timeZone);
				if (earliest !== void 0) break;
			}
			if (earliest !== void 0 && earliest > decision) {
				date = date.subtract({ days: 1 });
				continue;
			}
			for (const minute of cronTimes(parsed, true)) {
				const candidate = resolveLocalInstant(date.toPlainDateTime({
					hour: Math.floor(minute / 60),
					minute: minute % 60
				}), timeZone);
				if (candidate === void 0 || candidate > decision || candidate < MIN_FOUR_DIGIT_YEAR_MS) continue;
				return Math.max(candidate, savedTarget);
			}
		}
		date = date.subtract({ days: 1 });
	}
	return savedTarget;
}
/** Parsed Cron value; expression and zone stay authoritative independently of any task. */
var Cron = class Cron {
	parsed;
	timeZone;
	constructor(parsed, timeZone) {
		this.parsed = parsed;
		this.timeZone = timeZone;
	}
	/** Immutable matched fields and canonical text for consumers such as rule descriptions. */
	get fields() {
		return this.parsed;
	}
	/** Canonical five-field expression, preserving Vixie star semantics. */
	get expression() {
		return this.parsed.expression;
	}
	/**
	* Parse one five-field expression and its explicit IANA zone.
	* @param expression - Five numeric Cron fields with Vixie day matching.
	* @param timeZone - UTC or an IANA Area/Location zone.
	* @returns A parsed value, or a syntax/zone refusal without task policy.
	*/
	static parse(expression, timeZone) {
		return parseRecurrence(() => {
			const parsed = parseCronExpression(expression);
			const zone = canonicalizeTimeZone(timeZone);
			if (zone.kind === "rejected") throw new RecurrenceInputError("time_zone", "Cron requires a valid UTC or IANA Area/Location zone.", { cause: zone });
			const rule = new Cron(parsed, zone.timeZone);
			Object.freeze(rule);
			return rule;
		});
	}
	/**
	* First strictly future occurrence, skipping gaps and choosing the earlier overlap.
	* @param after - Representable epoch milliseconds that the occurrence must exceed.
	* @returns The UTC occurrence, or exhaustion of the bounded search.
	*/
	next(after) {
		if (!isFourDigitYearInstant(after)) throw new RangeError("Cron lower bound must be a four-digit-year instant");
		return nextCronTarget(this.parsed, this.timeZone, after);
	}
	/**
	* Latest due occurrence and first future occurrence, without replaying a backlog.
	* @param scheduledAt - Canonical four-digit-year UTC occurrence with milliseconds, retained across zone-data changes.
	* @param acceptedAt - Representable decision time at or after that occurrence.
	* @returns The latest due occurrence and optional future successor.
	* @throws RangeError when either instant is invalid or the decision precedes the committed occurrence.
	*/
	resolve(scheduledAt, acceptedAt) {
		const savedTarget = recurrenceDecision(scheduledAt, acceptedAt);
		const occurrenceAt = new Date(latestCronOccurrence(this.parsed, this.timeZone, acceptedAt, savedTarget)).toISOString();
		const nextScheduledAt = this.next(acceptedAt);
		return Object.freeze(nextScheduledAt === void 0 ? { occurrenceAt } : {
			occurrenceAt,
			nextScheduledAt
		});
	}
};
// ../dsh-rust-port-checks/original-841f76d/node_modules/.pnpm/rrule@2.8.1/node_modules/rrule/dist/esm/weekday.js
var ALL_WEEKDAYS = [
	"MO",
	"TU",
	"WE",
	"TH",
	"FR",
	"SA",
	"SU"
];
var Weekday = function() {
	function Weekday(weekday, n) {
		if (n === 0) throw new Error("Can't create weekday with n == 0");
		this.weekday = weekday;
		this.n = n;
	}
	Weekday.fromStr = function(str) {
		return new Weekday(ALL_WEEKDAYS.indexOf(str));
	};
	Weekday.prototype.nth = function(n) {
		return this.n === n ? this : new Weekday(this.weekday, n);
	};
	Weekday.prototype.equals = function(other) {
		return this.weekday === other.weekday && this.n === other.n;
	};
	Weekday.prototype.toString = function() {
		var s = ALL_WEEKDAYS[this.weekday];
		if (this.n) s = (this.n > 0 ? "+" : "") + String(this.n) + s;
		return s;
	};
	Weekday.prototype.getJsWeekday = function() {
		return this.weekday === 6 ? 0 : this.weekday + 1;
	};
	return Weekday;
}();
// ../dsh-rust-port-checks/original-841f76d/node_modules/.pnpm/rrule@2.8.1/node_modules/rrule/dist/esm/helpers.js
var isPresent = function(value) {
	return value !== null && value !== void 0;
};
var isNumber = function(value) {
	return typeof value === "number";
};
var isWeekdayStr = function(value) {
	return typeof value === "string" && ALL_WEEKDAYS.includes(value);
};
var isArray = Array.isArray;
/**
* Simplified version of python's range()
*/
var range = function(start, end) {
	if (end === void 0) end = start;
	if (arguments.length === 1) {
		end = start;
		start = 0;
	}
	var rang = [];
	for (var i = start; i < end; i++) rang.push(i);
	return rang;
};
var repeat = function(value, times) {
	var i = 0;
	var array = [];
	if (isArray(value)) for (; i < times; i++) array[i] = [].concat(value);
	else for (; i < times; i++) array[i] = value;
	return array;
};
var toArray = function(item) {
	if (isArray(item)) return item;
	return [item];
};
function padStart(item, targetLength, padString) {
	if (padString === void 0) padString = " ";
	var str = String(item);
	targetLength = targetLength >> 0;
	if (str.length > targetLength) return String(str);
	targetLength = targetLength - str.length;
	if (targetLength > padString.length) padString += repeat(padString, targetLength / padString.length);
	return padString.slice(0, targetLength) + String(str);
}
/**
* Python like split
*/
var split = function(str, sep, num) {
	var splits = str.split(sep);
	return num ? splits.slice(0, num).concat([splits.slice(num).join(sep)]) : splits;
};
/**
* closure/goog/math/math.js:modulo
* Copyright 2006 The Closure Library Authors.
* The % operator in JavaScript returns the remainder of a / b, but differs from
* some other languages in that the result will have the same sign as the
* dividend. For example, -1 % 8 == -1, whereas in some other languages
* (such as Python) the result would be 7. This function emulates the more
* correct modulo behavior, which is useful for certain applications such as
* calculating an offset index in a circular list.
*
* @param {number} a The dividend.
* @param {number} b The divisor.
* @return {number} a % b where the result is between 0 and b (either 0 <= x < b
* or b < x <= 0, depending on the sign of b).
*/
var pymod = function(a, b) {
	var r = a % b;
	return r * b < 0 ? r + b : r;
};
/**
* @see: <http://docs.python.org/library/functions.html#divmod>
*/
var divmod = function(a, b) {
	return {
		div: Math.floor(a / b),
		mod: pymod(a, b)
	};
};
var empty = function(obj) {
	return !isPresent(obj) || obj.length === 0;
};
/**
* Python-like boolean
*
* @return {Boolean} value of an object/primitive, taking into account
* the fact that in Python an empty list's/tuple's
* boolean value is False, whereas in JS it's true
*/
var notEmpty = function(obj) {
	return !empty(obj);
};
/**
* Return true if a value is in an array
*/
var includes = function(arr, val) {
	return notEmpty(arr) && arr.indexOf(val) !== -1;
};
// ../dsh-rust-port-checks/original-841f76d/node_modules/.pnpm/rrule@2.8.1/node_modules/rrule/dist/esm/dateutil.js
var datetime = function(y, m, d, h, i, s) {
	if (h === void 0) h = 0;
	if (i === void 0) i = 0;
	if (s === void 0) s = 0;
	return new Date(Date.UTC(y, m - 1, d, h, i, s));
};
/**
* General date-related utilities.
* Also handles several incompatibilities between JavaScript and Python
*
*/
var MONTH_DAYS = [
	31,
	28,
	31,
	30,
	31,
	30,
	31,
	31,
	30,
	31,
	30,
	31
];
/**
* Number of milliseconds of one day
*/
var ONE_DAY = 864e5;
/**
* Python uses 1-Jan-1 as the base for calculating ordinals but we don't
* want to confuse the JS engine with milliseconds > Number.MAX_NUMBER,
* therefore we use 1-Jan-1970 instead
*/
var ORDINAL_BASE = datetime(1970, 1, 1);
/**
* Python: MO-SU: 0 - 6
* JS: SU-SAT 0 - 6
*/
var PY_WEEKDAYS = [
	6,
	0,
	1,
	2,
	3,
	4,
	5
];
var isLeapYear = function(year) {
	return year % 4 === 0 && year % 100 !== 0 || year % 400 === 0;
};
var isDate = function(value) {
	return value instanceof Date;
};
var isValidDate = function(value) {
	return isDate(value) && !isNaN(value.getTime());
};
/**
* @see: <http://www.mcfedries.com/JavaScript/DaysBetween.asp>
*/
var daysBetween = function(date1, date2) {
	var differencems = date1.getTime() - date2.getTime();
	return Math.round(differencems / ONE_DAY);
};
/**
* @see: <http://docs.python.org/library/datetime.html#datetime.date.toordinal>
*/
var toOrdinal = function(date) {
	return daysBetween(date, ORDINAL_BASE);
};
/**
* @see - <http://docs.python.org/library/datetime.html#datetime.date.fromordinal>
*/
var fromOrdinal = function(ordinal) {
	return new Date(ORDINAL_BASE.getTime() + ordinal * ONE_DAY);
};
var getMonthDays = function(date) {
	var month = date.getUTCMonth();
	return month === 1 && isLeapYear(date.getUTCFullYear()) ? 29 : MONTH_DAYS[month];
};
/**
* @return {Number} python-like weekday
*/
var getWeekday = function(date) {
	return PY_WEEKDAYS[date.getUTCDay()];
};
/**
* @see: <http://docs.python.org/library/calendar.html#calendar.monthrange>
*/
var monthRange = function(year, month) {
	var date = datetime(year, month + 1, 1);
	return [getWeekday(date), getMonthDays(date)];
};
/**
* @see: <http://docs.python.org/library/datetime.html#datetime.datetime.combine>
*/
var combine = function(date, time) {
	time = time || date;
	return new Date(Date.UTC(date.getUTCFullYear(), date.getUTCMonth(), date.getUTCDate(), time.getHours(), time.getMinutes(), time.getSeconds(), time.getMilliseconds()));
};
var clone = function(date) {
	return new Date(date.getTime());
};
var cloneDates = function(dates) {
	var clones = [];
	for (var i = 0; i < dates.length; i++) clones.push(clone(dates[i]));
	return clones;
};
/**
* Sorts an array of Date or Time objects
*/
var sort = function(dates) {
	dates.sort(function(a, b) {
		return a.getTime() - b.getTime();
	});
};
var timeToUntilString = function(time, utc) {
	if (utc === void 0) utc = true;
	var date = new Date(time);
	return [
		padStart(date.getUTCFullYear().toString(), 4, "0"),
		padStart(date.getUTCMonth() + 1, 2, "0"),
		padStart(date.getUTCDate(), 2, "0"),
		"T",
		padStart(date.getUTCHours(), 2, "0"),
		padStart(date.getUTCMinutes(), 2, "0"),
		padStart(date.getUTCSeconds(), 2, "0"),
		utc ? "Z" : ""
	].join("");
};
var untilStringToDate = function(until) {
	var bits = /^(\d{4})(\d{2})(\d{2})(T(\d{2})(\d{2})(\d{2})Z?)?$/.exec(until);
	if (!bits) throw new Error("Invalid UNTIL value: ".concat(until));
	return new Date(Date.UTC(parseInt(bits[1], 10), parseInt(bits[2], 10) - 1, parseInt(bits[3], 10), parseInt(bits[5], 10) || 0, parseInt(bits[6], 10) || 0, parseInt(bits[7], 10) || 0));
};
var dateTZtoISO8601 = function(date, timeZone) {
	return date.toLocaleString("sv-SE", { timeZone }).replace(" ", "T") + "Z";
};
var dateInTimeZone = function(date, timeZone) {
	var localTimeZone = Intl.DateTimeFormat().resolvedOptions().timeZone;
	var dateInLocalTZ = new Date(dateTZtoISO8601(date, localTimeZone));
	var tzOffset = new Date(dateTZtoISO8601(date, timeZone !== null && timeZone !== void 0 ? timeZone : "UTC")).getTime() - dateInLocalTZ.getTime();
	return new Date(date.getTime() - tzOffset);
};
// ../dsh-rust-port-checks/original-841f76d/node_modules/.pnpm/rrule@2.8.1/node_modules/rrule/dist/esm/iterresult.js
/**
* This class helps us to emulate python's generators, sorta.
*/
var IterResult = function() {
	function IterResult(method, args) {
		this.minDate = null;
		this.maxDate = null;
		this._result = [];
		this.total = 0;
		this.method = method;
		this.args = args;
		if (method === "between") {
			this.maxDate = args.inc ? args.before : /* @__PURE__ */ new Date(args.before.getTime() - 1);
			this.minDate = args.inc ? args.after : new Date(args.after.getTime() + 1);
		} else if (method === "before") this.maxDate = args.inc ? args.dt : /* @__PURE__ */ new Date(args.dt.getTime() - 1);
		else if (method === "after") this.minDate = args.inc ? args.dt : new Date(args.dt.getTime() + 1);
	}
	/**
	* Possibly adds a date into the result.
	*
	* @param {Date} date - the date isn't necessarly added to the result
	* list (if it is too late/too early)
	* @return {Boolean} true if it makes sense to continue the iteration
	* false if we're done.
	*/
	IterResult.prototype.accept = function(date) {
		++this.total;
		var tooEarly = this.minDate && date < this.minDate;
		var tooLate = this.maxDate && date > this.maxDate;
		if (this.method === "between") {
			if (tooEarly) return true;
			if (tooLate) return false;
		} else if (this.method === "before") {
			if (tooLate) return false;
		} else if (this.method === "after") {
			if (tooEarly) return true;
			this.add(date);
			return false;
		}
		return this.add(date);
	};
	/**
	*
	* @param {Date} date that is part of the result.
	* @return {Boolean} whether we are interested in more values.
	*/
	IterResult.prototype.add = function(date) {
		this._result.push(date);
		return true;
	};
	/**
	* 'before' and 'after' return only one date, whereas 'all'
	* and 'between' an array.
	*
	* @return {Date,Array?}
	*/
	IterResult.prototype.getValue = function() {
		var res = this._result;
		switch (this.method) {
			case "all":
			case "between": return res;
			default: return res.length ? res[res.length - 1] : null;
		}
	};
	IterResult.prototype.clone = function() {
		return new IterResult(this.method, this.args);
	};
	return IterResult;
}();
// ../dsh-rust-port-checks/original-841f76d/node_modules/.pnpm/tslib@2.8.1/node_modules/tslib/tslib.es6.mjs
/******************************************************************************
Copyright (c) Microsoft Corporation.

Permission to use, copy, modify, and/or distribute this software for any
purpose with or without fee is hereby granted.

THE SOFTWARE IS PROVIDED "AS IS" AND THE AUTHOR DISCLAIMS ALL WARRANTIES WITH
REGARD TO THIS SOFTWARE INCLUDING ALL IMPLIED WARRANTIES OF MERCHANTABILITY
AND FITNESS. IN NO EVENT SHALL THE AUTHOR BE LIABLE FOR ANY SPECIAL, DIRECT,
INDIRECT, OR CONSEQUENTIAL DAMAGES OR ANY DAMAGES WHATSOEVER RESULTING FROM
LOSS OF USE, DATA OR PROFITS, WHETHER IN AN ACTION OF CONTRACT, NEGLIGENCE OR
OTHER TORTIOUS ACTION, ARISING OUT OF OR IN CONNECTION WITH THE USE OR
PERFORMANCE OF THIS SOFTWARE.
***************************************************************************** */
var extendStatics = function(d, b) {
	extendStatics = Object.setPrototypeOf || { __proto__: [] } instanceof Array && function(d, b) {
		d.__proto__ = b;
	} || function(d, b) {
		for (var p in b) if (Object.prototype.hasOwnProperty.call(b, p)) d[p] = b[p];
	};
	return extendStatics(d, b);
};
function __extends(d, b) {
	if (typeof b !== "function" && b !== null) throw new TypeError("Class extends value " + String(b) + " is not a constructor or null");
	extendStatics(d, b);
	function __() {
		this.constructor = d;
	}
	d.prototype = b === null ? Object.create(b) : (__.prototype = b.prototype, new __());
}
var __assign = function() {
	__assign = Object.assign || function __assign(t) {
		for (var s, i = 1, n = arguments.length; i < n; i++) {
			s = arguments[i];
			for (var p in s) if (Object.prototype.hasOwnProperty.call(s, p)) t[p] = s[p];
		}
		return t;
	};
	return __assign.apply(this, arguments);
};
function __spreadArray(to, from, pack) {
	if (pack || arguments.length === 2) {
		for (var i = 0, l = from.length, ar; i < l; i++) if (ar || !(i in from)) {
			if (!ar) ar = Array.prototype.slice.call(from, 0, i);
			ar[i] = from[i];
		}
	}
	return to.concat(ar || Array.prototype.slice.call(from));
}
// ../dsh-rust-port-checks/original-841f76d/node_modules/.pnpm/rrule@2.8.1/node_modules/rrule/dist/esm/callbackiterresult.js
/**
* IterResult subclass that calls a callback function on each add,
* and stops iterating when the callback returns false.
*/
var CallbackIterResult = function(_super) {
	__extends(CallbackIterResult, _super);
	function CallbackIterResult(method, args, iterator) {
		var _this = _super.call(this, method, args) || this;
		_this.iterator = iterator;
		return _this;
	}
	CallbackIterResult.prototype.add = function(date) {
		if (this.iterator(date, this._result.length)) {
			this._result.push(date);
			return true;
		}
		return false;
	};
	return CallbackIterResult;
}(IterResult);
// ../dsh-rust-port-checks/original-841f76d/node_modules/.pnpm/rrule@2.8.1/node_modules/rrule/dist/esm/nlp/i18n.js
var ENGLISH = {
	dayNames: [
		"Sunday",
		"Monday",
		"Tuesday",
		"Wednesday",
		"Thursday",
		"Friday",
		"Saturday"
	],
	monthNames: [
		"January",
		"February",
		"March",
		"April",
		"May",
		"June",
		"July",
		"August",
		"September",
		"October",
		"November",
		"December"
	],
	tokens: {
		SKIP: /^[ \r\n\t]+|^\.$/,
		number: /^[1-9][0-9]*/,
		numberAsText: /^(one|two|three)/i,
		every: /^every/i,
		"day(s)": /^days?/i,
		"weekday(s)": /^weekdays?/i,
		"week(s)": /^weeks?/i,
		"hour(s)": /^hours?/i,
		"minute(s)": /^minutes?/i,
		"month(s)": /^months?/i,
		"year(s)": /^years?/i,
		on: /^(on|in)/i,
		at: /^(at)/i,
		the: /^the/i,
		first: /^first/i,
		second: /^second/i,
		third: /^third/i,
		nth: /^([1-9][0-9]*)(\.|th|nd|rd|st)/i,
		last: /^last/i,
		for: /^for/i,
		"time(s)": /^times?/i,
		until: /^(un)?til/i,
		monday: /^mo(n(day)?)?/i,
		tuesday: /^tu(e(s(day)?)?)?/i,
		wednesday: /^we(d(n(esday)?)?)?/i,
		thursday: /^th(u(r(sday)?)?)?/i,
		friday: /^fr(i(day)?)?/i,
		saturday: /^sa(t(urday)?)?/i,
		sunday: /^su(n(day)?)?/i,
		january: /^jan(uary)?/i,
		february: /^feb(ruary)?/i,
		march: /^mar(ch)?/i,
		april: /^apr(il)?/i,
		may: /^may/i,
		june: /^june?/i,
		july: /^july?/i,
		august: /^aug(ust)?/i,
		september: /^sep(t(ember)?)?/i,
		october: /^oct(ober)?/i,
		november: /^nov(ember)?/i,
		december: /^dec(ember)?/i,
		comma: /^(,\s*|(and|or)\s*)+/i
	}
};
// ../dsh-rust-port-checks/original-841f76d/node_modules/.pnpm/rrule@2.8.1/node_modules/rrule/dist/esm/nlp/totext.js
/**
* Return true if a value is in an array
*/
var contains = function(arr, val) {
	return arr.indexOf(val) !== -1;
};
var defaultGetText = function(id) {
	return id.toString();
};
var defaultDateFormatter = function(year, month, day) {
	return "".concat(month, " ").concat(day, ", ").concat(year);
};
/**
*
* @param {RRule} rrule
* Optional:
* @param {Function} gettext function
* @param {Object} language definition
* @constructor
*/
var ToText = function() {
	function ToText(rrule, gettext, language, dateFormatter) {
		if (gettext === void 0) gettext = defaultGetText;
		if (language === void 0) language = ENGLISH;
		if (dateFormatter === void 0) dateFormatter = defaultDateFormatter;
		this.text = [];
		this.language = language || ENGLISH;
		this.gettext = gettext;
		this.dateFormatter = dateFormatter;
		this.rrule = rrule;
		this.options = rrule.options;
		this.origOptions = rrule.origOptions;
		if (this.origOptions.bymonthday) {
			var bymonthday = [].concat(this.options.bymonthday);
			var bynmonthday = [].concat(this.options.bynmonthday);
			bymonthday.sort(function(a, b) {
				return a - b;
			});
			bynmonthday.sort(function(a, b) {
				return b - a;
			});
			this.bymonthday = bymonthday.concat(bynmonthday);
			if (!this.bymonthday.length) this.bymonthday = null;
		}
		if (isPresent(this.origOptions.byweekday)) {
			var byweekday = !isArray(this.origOptions.byweekday) ? [this.origOptions.byweekday] : this.origOptions.byweekday;
			var days = String(byweekday);
			this.byweekday = {
				allWeeks: byweekday.filter(function(weekday) {
					return !weekday.n;
				}),
				someWeeks: byweekday.filter(function(weekday) {
					return Boolean(weekday.n);
				}),
				isWeekdays: days.indexOf("MO") !== -1 && days.indexOf("TU") !== -1 && days.indexOf("WE") !== -1 && days.indexOf("TH") !== -1 && days.indexOf("FR") !== -1 && days.indexOf("SA") === -1 && days.indexOf("SU") === -1,
				isEveryDay: days.indexOf("MO") !== -1 && days.indexOf("TU") !== -1 && days.indexOf("WE") !== -1 && days.indexOf("TH") !== -1 && days.indexOf("FR") !== -1 && days.indexOf("SA") !== -1 && days.indexOf("SU") !== -1
			};
			var sortWeekDays = function(a, b) {
				return a.weekday - b.weekday;
			};
			this.byweekday.allWeeks.sort(sortWeekDays);
			this.byweekday.someWeeks.sort(sortWeekDays);
			if (!this.byweekday.allWeeks.length) this.byweekday.allWeeks = null;
			if (!this.byweekday.someWeeks.length) this.byweekday.someWeeks = null;
		} else this.byweekday = null;
	}
	/**
	* Test whether the rrule can be fully converted to text.
	*
	* @param {RRule} rrule
	* @return {Boolean}
	*/
	ToText.isFullyConvertible = function(rrule) {
		var canConvert = true;
		if (!(rrule.options.freq in ToText.IMPLEMENTED)) return false;
		if (rrule.origOptions.until && rrule.origOptions.count) return false;
		for (var key in rrule.origOptions) {
			if (contains([
				"dtstart",
				"tzid",
				"wkst",
				"freq"
			], key)) return true;
			if (!contains(ToText.IMPLEMENTED[rrule.options.freq], key)) return false;
		}
		return canConvert;
	};
	ToText.prototype.isFullyConvertible = function() {
		return ToText.isFullyConvertible(this.rrule);
	};
	/**
	* Perform the conversion. Only some of the frequencies are supported.
	* If some of the rrule's options aren't supported, they'll
	* be omitted from the output an "(~ approximate)" will be appended.
	*
	* @return {*}
	*/
	ToText.prototype.toString = function() {
		var gettext = this.gettext;
		if (!(this.options.freq in ToText.IMPLEMENTED)) return gettext("RRule error: Unable to fully convert this rrule to text");
		this.text = [gettext("every")];
		this[RRule$1.FREQUENCIES[this.options.freq]]();
		if (this.options.until) {
			this.add(gettext("until"));
			var until = this.options.until;
			this.add(this.dateFormatter(until.getUTCFullYear(), this.language.monthNames[until.getUTCMonth()], until.getUTCDate()));
		} else if (this.options.count) this.add(gettext("for")).add(this.options.count.toString()).add(this.plural(this.options.count) ? gettext("times") : gettext("time"));
		if (!this.isFullyConvertible()) this.add(gettext("(~ approximate)"));
		return this.text.join("");
	};
	ToText.prototype.HOURLY = function() {
		var gettext = this.gettext;
		if (this.options.interval !== 1) this.add(this.options.interval.toString());
		this.add(this.plural(this.options.interval) ? gettext("hours") : gettext("hour"));
	};
	ToText.prototype.MINUTELY = function() {
		var gettext = this.gettext;
		if (this.options.interval !== 1) this.add(this.options.interval.toString());
		this.add(this.plural(this.options.interval) ? gettext("minutes") : gettext("minute"));
	};
	ToText.prototype.DAILY = function() {
		var gettext = this.gettext;
		if (this.options.interval !== 1) this.add(this.options.interval.toString());
		if (this.byweekday && this.byweekday.isWeekdays) this.add(this.plural(this.options.interval) ? gettext("weekdays") : gettext("weekday"));
		else this.add(this.plural(this.options.interval) ? gettext("days") : gettext("day"));
		if (this.origOptions.bymonth) {
			this.add(gettext("in"));
			this._bymonth();
		}
		if (this.bymonthday) this._bymonthday();
		else if (this.byweekday) this._byweekday();
		else if (this.origOptions.byhour) this._byhour();
	};
	ToText.prototype.WEEKLY = function() {
		var gettext = this.gettext;
		if (this.options.interval !== 1) this.add(this.options.interval.toString()).add(this.plural(this.options.interval) ? gettext("weeks") : gettext("week"));
		if (this.byweekday && this.byweekday.isWeekdays) {
			if (this.options.interval === 1) this.add(this.plural(this.options.interval) ? gettext("weekdays") : gettext("weekday"));
			else this.add(gettext("on")).add(gettext("weekdays"));
		} else if (this.byweekday && this.byweekday.isEveryDay) this.add(this.plural(this.options.interval) ? gettext("days") : gettext("day"));
		else {
			if (this.options.interval === 1) this.add(gettext("week"));
			if (this.origOptions.bymonth) {
				this.add(gettext("in"));
				this._bymonth();
			}
			if (this.bymonthday) this._bymonthday();
			else if (this.byweekday) this._byweekday();
			if (this.origOptions.byhour) this._byhour();
		}
	};
	ToText.prototype.MONTHLY = function() {
		var gettext = this.gettext;
		if (this.origOptions.bymonth) {
			if (this.options.interval !== 1) {
				this.add(this.options.interval.toString()).add(gettext("months"));
				if (this.plural(this.options.interval)) this.add(gettext("in"));
			}
			this._bymonth();
		} else {
			if (this.options.interval !== 1) this.add(this.options.interval.toString());
			this.add(this.plural(this.options.interval) ? gettext("months") : gettext("month"));
		}
		if (this.bymonthday) this._bymonthday();
		else if (this.byweekday && this.byweekday.isWeekdays) this.add(gettext("on")).add(gettext("weekdays"));
		else if (this.byweekday) this._byweekday();
	};
	ToText.prototype.YEARLY = function() {
		var gettext = this.gettext;
		if (this.origOptions.bymonth) {
			if (this.options.interval !== 1) {
				this.add(this.options.interval.toString());
				this.add(gettext("years"));
			}
			this._bymonth();
		} else {
			if (this.options.interval !== 1) this.add(this.options.interval.toString());
			this.add(this.plural(this.options.interval) ? gettext("years") : gettext("year"));
		}
		if (this.bymonthday) this._bymonthday();
		else if (this.byweekday) this._byweekday();
		if (this.options.byyearday) this.add(gettext("on the")).add(this.list(this.options.byyearday, this.nth, gettext("and"))).add(gettext("day"));
		if (this.options.byweekno) this.add(gettext("in")).add(this.plural(this.options.byweekno.length) ? gettext("weeks") : gettext("week")).add(this.list(this.options.byweekno, void 0, gettext("and")));
	};
	ToText.prototype._bymonthday = function() {
		var gettext = this.gettext;
		if (this.byweekday && this.byweekday.allWeeks) this.add(gettext("on")).add(this.list(this.byweekday.allWeeks, this.weekdaytext, gettext("or"))).add(gettext("the")).add(this.list(this.bymonthday, this.nth, gettext("or")));
		else this.add(gettext("on the")).add(this.list(this.bymonthday, this.nth, gettext("and")));
	};
	ToText.prototype._byweekday = function() {
		var gettext = this.gettext;
		if (this.byweekday.allWeeks && !this.byweekday.isWeekdays) this.add(gettext("on")).add(this.list(this.byweekday.allWeeks, this.weekdaytext));
		if (this.byweekday.someWeeks) {
			if (this.byweekday.allWeeks) this.add(gettext("and"));
			this.add(gettext("on the")).add(this.list(this.byweekday.someWeeks, this.weekdaytext, gettext("and")));
		}
	};
	ToText.prototype._byhour = function() {
		var gettext = this.gettext;
		this.add(gettext("at")).add(this.list(this.origOptions.byhour, void 0, gettext("and")));
	};
	ToText.prototype._bymonth = function() {
		this.add(this.list(this.options.bymonth, this.monthtext, this.gettext("and")));
	};
	ToText.prototype.nth = function(n) {
		n = parseInt(n.toString(), 10);
		var nth;
		var gettext = this.gettext;
		if (n === -1) return gettext("last");
		var npos = Math.abs(n);
		switch (npos) {
			case 1:
			case 21:
			case 31:
				nth = npos + gettext("st");
				break;
			case 2:
			case 22:
				nth = npos + gettext("nd");
				break;
			case 3:
			case 23:
				nth = npos + gettext("rd");
				break;
			default: nth = npos + gettext("th");
		}
		return n < 0 ? nth + " " + gettext("last") : nth;
	};
	ToText.prototype.monthtext = function(m) {
		return this.language.monthNames[m - 1];
	};
	ToText.prototype.weekdaytext = function(wday) {
		var weekday = isNumber(wday) ? (wday + 1) % 7 : wday.getJsWeekday();
		return (wday.n ? this.nth(wday.n) + " " : "") + this.language.dayNames[weekday];
	};
	ToText.prototype.plural = function(n) {
		return n % 100 !== 1;
	};
	ToText.prototype.add = function(s) {
		this.text.push(" ");
		this.text.push(s);
		return this;
	};
	ToText.prototype.list = function(arr, callback, finalDelim, delim) {
		var _this = this;
		if (delim === void 0) delim = ",";
		if (!isArray(arr)) arr = [arr];
		var delimJoin = function(array, delimiter, finalDelimiter) {
			var list = "";
			for (var i = 0; i < array.length; i++) {
				if (i !== 0) {
					if (i === array.length - 1) list += " " + finalDelimiter + " ";
					else list += delimiter + " ";
				}
				list += array[i];
			}
			return list;
		};
		callback = callback || function(o) {
			return o.toString();
		};
		var realCallback = function(arg) {
			return callback && callback.call(_this, arg);
		};
		if (finalDelim) return delimJoin(arr.map(realCallback), delim, finalDelim);
		else return arr.map(realCallback).join(delim + " ");
	};
	return ToText;
}();
// ../dsh-rust-port-checks/original-841f76d/node_modules/.pnpm/rrule@2.8.1/node_modules/rrule/dist/esm/nlp/parsetext.js
var Parser = function() {
	function Parser(rules) {
		this.done = true;
		this.rules = rules;
	}
	Parser.prototype.start = function(text) {
		this.text = text;
		this.done = false;
		return this.nextSymbol();
	};
	Parser.prototype.isDone = function() {
		return this.done && this.symbol === null;
	};
	Parser.prototype.nextSymbol = function() {
		var best;
		var bestSymbol;
		this.symbol = null;
		this.value = null;
		do {
			if (this.done) return false;
			var rule = void 0;
			best = null;
			for (var name_1 in this.rules) {
				rule = this.rules[name_1];
				var match = rule.exec(this.text);
				if (match) {
					if (best === null || match[0].length > best[0].length) {
						best = match;
						bestSymbol = name_1;
					}
				}
			}
			if (best != null) {
				this.text = this.text.substr(best[0].length);
				if (this.text === "") this.done = true;
			}
			if (best == null) {
				this.done = true;
				this.symbol = null;
				this.value = null;
				return;
			}
		} while (bestSymbol === "SKIP");
		this.symbol = bestSymbol;
		this.value = best;
		return true;
	};
	Parser.prototype.accept = function(name) {
		if (this.symbol === name) {
			if (this.value) {
				var v = this.value;
				this.nextSymbol();
				return v;
			}
			this.nextSymbol();
			return true;
		}
		return false;
	};
	Parser.prototype.acceptNumber = function() {
		return this.accept("number");
	};
	Parser.prototype.expect = function(name) {
		if (this.accept(name)) return true;
		throw new Error("expected " + name + " but found " + this.symbol);
	};
	return Parser;
}();
function parseText(text, language) {
	if (language === void 0) language = ENGLISH;
	var options = {};
	var ttr = new Parser(language.tokens);
	if (!ttr.start(text)) return null;
	S();
	return options;
	function S() {
		ttr.expect("every");
		var n = ttr.acceptNumber();
		if (n) options.interval = parseInt(n[0], 10);
		if (ttr.isDone()) throw new Error("Unexpected end");
		switch (ttr.symbol) {
			case "day(s)":
				options.freq = RRule$1.DAILY;
				if (ttr.nextSymbol()) {
					AT();
					F();
				}
				break;
			case "weekday(s)":
				options.freq = RRule$1.WEEKLY;
				options.byweekday = [
					RRule$1.MO,
					RRule$1.TU,
					RRule$1.WE,
					RRule$1.TH,
					RRule$1.FR
				];
				ttr.nextSymbol();
				AT();
				F();
				break;
			case "week(s)":
				options.freq = RRule$1.WEEKLY;
				if (ttr.nextSymbol()) {
					ON();
					AT();
					F();
				}
				break;
			case "hour(s)":
				options.freq = RRule$1.HOURLY;
				if (ttr.nextSymbol()) {
					ON();
					F();
				}
				break;
			case "minute(s)":
				options.freq = RRule$1.MINUTELY;
				if (ttr.nextSymbol()) {
					ON();
					F();
				}
				break;
			case "month(s)":
				options.freq = RRule$1.MONTHLY;
				if (ttr.nextSymbol()) {
					ON();
					F();
				}
				break;
			case "year(s)":
				options.freq = RRule$1.YEARLY;
				if (ttr.nextSymbol()) {
					ON();
					F();
				}
				break;
			case "monday":
			case "tuesday":
			case "wednesday":
			case "thursday":
			case "friday":
			case "saturday":
			case "sunday":
				options.freq = RRule$1.WEEKLY;
				options.byweekday = [RRule$1[ttr.symbol.substr(0, 2).toUpperCase()]];
				if (!ttr.nextSymbol()) return;
				while (ttr.accept("comma")) {
					if (ttr.isDone()) throw new Error("Unexpected end");
					var wkd = decodeWKD();
					if (!wkd) throw new Error("Unexpected symbol " + ttr.symbol + ", expected weekday");
					options.byweekday.push(RRule$1[wkd]);
					ttr.nextSymbol();
				}
				AT();
				MDAYs();
				F();
				break;
			case "january":
			case "february":
			case "march":
			case "april":
			case "may":
			case "june":
			case "july":
			case "august":
			case "september":
			case "october":
			case "november":
			case "december":
				options.freq = RRule$1.YEARLY;
				options.bymonth = [decodeM()];
				if (!ttr.nextSymbol()) return;
				while (ttr.accept("comma")) {
					if (ttr.isDone()) throw new Error("Unexpected end");
					var m = decodeM();
					if (!m) throw new Error("Unexpected symbol " + ttr.symbol + ", expected month");
					options.bymonth.push(m);
					ttr.nextSymbol();
				}
				ON();
				F();
				break;
			default: throw new Error("Unknown symbol");
		}
	}
	function ON() {
		var on = ttr.accept("on");
		var the = ttr.accept("the");
		if (!(on || the)) return;
		do {
			var nth = decodeNTH();
			var wkd = decodeWKD();
			var m = decodeM();
			if (nth) {
				if (wkd) {
					ttr.nextSymbol();
					if (!options.byweekday) options.byweekday = [];
					options.byweekday.push(RRule$1[wkd].nth(nth));
				} else {
					if (!options.bymonthday) options.bymonthday = [];
					options.bymonthday.push(nth);
					ttr.accept("day(s)");
				}
			} else if (wkd) {
				ttr.nextSymbol();
				if (!options.byweekday) options.byweekday = [];
				options.byweekday.push(RRule$1[wkd]);
			} else if (ttr.symbol === "weekday(s)") {
				ttr.nextSymbol();
				if (!options.byweekday) options.byweekday = [
					RRule$1.MO,
					RRule$1.TU,
					RRule$1.WE,
					RRule$1.TH,
					RRule$1.FR
				];
			} else if (ttr.symbol === "week(s)") {
				ttr.nextSymbol();
				var n = ttr.acceptNumber();
				if (!n) throw new Error("Unexpected symbol " + ttr.symbol + ", expected week number");
				options.byweekno = [parseInt(n[0], 10)];
				while (ttr.accept("comma")) {
					n = ttr.acceptNumber();
					if (!n) throw new Error("Unexpected symbol " + ttr.symbol + "; expected monthday");
					options.byweekno.push(parseInt(n[0], 10));
				}
			} else if (m) {
				ttr.nextSymbol();
				if (!options.bymonth) options.bymonth = [];
				options.bymonth.push(m);
			} else return;
		} while (ttr.accept("comma") || ttr.accept("the") || ttr.accept("on"));
	}
	function AT() {
		if (!ttr.accept("at")) return;
		do {
			var n = ttr.acceptNumber();
			if (!n) throw new Error("Unexpected symbol " + ttr.symbol + ", expected hour");
			options.byhour = [parseInt(n[0], 10)];
			while (ttr.accept("comma")) {
				n = ttr.acceptNumber();
				if (!n) throw new Error("Unexpected symbol " + ttr.symbol + "; expected hour");
				options.byhour.push(parseInt(n[0], 10));
			}
		} while (ttr.accept("comma") || ttr.accept("at"));
	}
	function decodeM() {
		switch (ttr.symbol) {
			case "january": return 1;
			case "february": return 2;
			case "march": return 3;
			case "april": return 4;
			case "may": return 5;
			case "june": return 6;
			case "july": return 7;
			case "august": return 8;
			case "september": return 9;
			case "october": return 10;
			case "november": return 11;
			case "december": return 12;
			default: return false;
		}
	}
	function decodeWKD() {
		switch (ttr.symbol) {
			case "monday":
			case "tuesday":
			case "wednesday":
			case "thursday":
			case "friday":
			case "saturday":
			case "sunday": return ttr.symbol.substr(0, 2).toUpperCase();
			default: return false;
		}
	}
	function decodeNTH() {
		switch (ttr.symbol) {
			case "last":
				ttr.nextSymbol();
				return -1;
			case "first":
				ttr.nextSymbol();
				return 1;
			case "second":
				ttr.nextSymbol();
				return ttr.accept("last") ? -2 : 2;
			case "third":
				ttr.nextSymbol();
				return ttr.accept("last") ? -3 : 3;
			case "nth":
				var v = parseInt(ttr.value[1], 10);
				if (v < -366 || v > 366) throw new Error("Nth out of range: " + v);
				ttr.nextSymbol();
				return ttr.accept("last") ? -v : v;
			default: return false;
		}
	}
	function MDAYs() {
		ttr.accept("on");
		ttr.accept("the");
		var nth = decodeNTH();
		if (!nth) return;
		options.bymonthday = [nth];
		ttr.nextSymbol();
		while (ttr.accept("comma")) {
			nth = decodeNTH();
			if (!nth) throw new Error("Unexpected symbol " + ttr.symbol + "; expected monthday");
			options.bymonthday.push(nth);
			ttr.nextSymbol();
		}
	}
	function F() {
		if (ttr.symbol === "until") {
			var date = Date.parse(ttr.text);
			if (!date) throw new Error("Cannot parse until date:" + ttr.text);
			options.until = new Date(date);
		} else if (ttr.accept("for")) {
			options.count = parseInt(ttr.value[0], 10);
			ttr.expect("number");
		}
	}
}
// ../dsh-rust-port-checks/original-841f76d/node_modules/.pnpm/rrule@2.8.1/node_modules/rrule/dist/esm/types.js
var Frequency;
(function(Frequency) {
	Frequency[Frequency["YEARLY"] = 0] = "YEARLY";
	Frequency[Frequency["MONTHLY"] = 1] = "MONTHLY";
	Frequency[Frequency["WEEKLY"] = 2] = "WEEKLY";
	Frequency[Frequency["DAILY"] = 3] = "DAILY";
	Frequency[Frequency["HOURLY"] = 4] = "HOURLY";
	Frequency[Frequency["MINUTELY"] = 5] = "MINUTELY";
	Frequency[Frequency["SECONDLY"] = 6] = "SECONDLY";
})(Frequency || (Frequency = {}));
function freqIsDailyOrGreater(freq) {
	return freq < Frequency.HOURLY;
}
// ../dsh-rust-port-checks/original-841f76d/node_modules/.pnpm/rrule@2.8.1/node_modules/rrule/dist/esm/nlp/index.js
/**
*
* Implementation of RRule.fromText() and RRule::toText().
*
*
* On the client side, this file needs to be included
* when those functions are used.
*
*/
/**
* Will be able to convert some of the below described rules from
* text format to a rule object.
*
*
* RULES
*
* Every ([n])
* day(s)
* | [weekday], ..., (and) [weekday]
* | weekday(s)
* | week(s)
* | month(s)
* | [month], ..., (and) [month]
* | year(s)
*
*
* Plus 0, 1, or multiple of these:
*
* on [weekday], ..., (or) [weekday] the [monthday], [monthday], ... (or) [monthday]
*
* on [weekday], ..., (and) [weekday]
*
* on the [monthday], [monthday], ... (and) [monthday] (day of the month)
*
* on the [nth-weekday], ..., (and) [nth-weekday] (of the month/year)
*
*
* Plus 0 or 1 of these:
*
* for [n] time(s)
*
* until [date]
*
* Plus (.)
*
*
* Definitely no supported for parsing:
*
* (for year):
* in week(s) [n], ..., (and) [n]
*
* on the [yearday], ..., (and) [n] day of the year
* on day [yearday], ..., (and) [n]
*
*
* NON-TERMINALS
*
* [n]: 1, 2 ..., one, two, three ..
* [month]: January, February, March, April, May, ... December
* [weekday]: Monday, ... Sunday
* [nth-weekday]: first [weekday], 2nd [weekday], ... last [weekday], ...
* [monthday]: first, 1., 2., 1st, 2nd, second, ... 31st, last day, 2nd last day, ..
* [date]:
* - [month] (0-31(,) ([year])),
* - (the) 0-31.(1-12.([year])),
* - (the) 0-31/(1-12/([year])),
* - [weekday]
*
* [year]: 0000, 0001, ... 01, 02, ..
*
* Definitely not supported for parsing:
*
* [yearday]: first, 1., 2., 1st, 2nd, second, ... 366th, last day, 2nd last day, ..
*
* @param {String} text
* @return {Object, Boolean} the rule, or null.
*/
var fromText = function(text, language) {
	if (language === void 0) language = ENGLISH;
	return new RRule$1(parseText(text, language) || void 0);
};
var common = [
	"count",
	"until",
	"interval",
	"byweekday",
	"bymonthday",
	"bymonth"
];
ToText.IMPLEMENTED = [];
ToText.IMPLEMENTED[Frequency.HOURLY] = common;
ToText.IMPLEMENTED[Frequency.MINUTELY] = common;
ToText.IMPLEMENTED[Frequency.DAILY] = ["byhour"].concat(common);
ToText.IMPLEMENTED[Frequency.WEEKLY] = common;
ToText.IMPLEMENTED[Frequency.MONTHLY] = common;
ToText.IMPLEMENTED[Frequency.YEARLY] = ["byweekno", "byyearday"].concat(common);
var toText = function(rrule, gettext, language, dateFormatter) {
	return new ToText(rrule, gettext, language, dateFormatter).toString();
};
var isFullyConvertible = ToText.isFullyConvertible;
// ../dsh-rust-port-checks/original-841f76d/node_modules/.pnpm/rrule@2.8.1/node_modules/rrule/dist/esm/datetime.js
var Time = function() {
	function Time(hour, minute, second, millisecond) {
		this.hour = hour;
		this.minute = minute;
		this.second = second;
		this.millisecond = millisecond || 0;
	}
	Time.prototype.getHours = function() {
		return this.hour;
	};
	Time.prototype.getMinutes = function() {
		return this.minute;
	};
	Time.prototype.getSeconds = function() {
		return this.second;
	};
	Time.prototype.getMilliseconds = function() {
		return this.millisecond;
	};
	Time.prototype.getTime = function() {
		return (this.hour * 60 * 60 + this.minute * 60 + this.second) * 1e3 + this.millisecond;
	};
	return Time;
}();
var DateTime = function(_super) {
	__extends(DateTime, _super);
	function DateTime(year, month, day, hour, minute, second, millisecond) {
		var _this = _super.call(this, hour, minute, second, millisecond) || this;
		_this.year = year;
		_this.month = month;
		_this.day = day;
		return _this;
	}
	DateTime.fromDate = function(date) {
		return new this(date.getUTCFullYear(), date.getUTCMonth() + 1, date.getUTCDate(), date.getUTCHours(), date.getUTCMinutes(), date.getUTCSeconds(), date.valueOf() % 1e3);
	};
	DateTime.prototype.getWeekday = function() {
		return getWeekday(new Date(this.getTime()));
	};
	DateTime.prototype.getTime = function() {
		return new Date(Date.UTC(this.year, this.month - 1, this.day, this.hour, this.minute, this.second, this.millisecond)).getTime();
	};
	DateTime.prototype.getDay = function() {
		return this.day;
	};
	DateTime.prototype.getMonth = function() {
		return this.month;
	};
	DateTime.prototype.getYear = function() {
		return this.year;
	};
	DateTime.prototype.addYears = function(years) {
		this.year += years;
	};
	DateTime.prototype.addMonths = function(months) {
		this.month += months;
		if (this.month > 12) {
			var yearDiv = Math.floor(this.month / 12);
			var monthMod = pymod(this.month, 12);
			this.month = monthMod;
			this.year += yearDiv;
			if (this.month === 0) {
				this.month = 12;
				--this.year;
			}
		}
	};
	DateTime.prototype.addWeekly = function(days, wkst) {
		if (wkst > this.getWeekday()) this.day += -(this.getWeekday() + 1 + (6 - wkst)) + days * 7;
		else this.day += -(this.getWeekday() - wkst) + days * 7;
		this.fixDay();
	};
	DateTime.prototype.addDaily = function(days) {
		this.day += days;
		this.fixDay();
	};
	DateTime.prototype.addHours = function(hours, filtered, byhour) {
		if (filtered) this.hour += Math.floor((23 - this.hour) / hours) * hours;
		for (;;) {
			this.hour += hours;
			var _a = divmod(this.hour, 24), dayDiv = _a.div, hourMod = _a.mod;
			if (dayDiv) {
				this.hour = hourMod;
				this.addDaily(dayDiv);
			}
			if (empty(byhour) || includes(byhour, this.hour)) break;
		}
	};
	DateTime.prototype.addMinutes = function(minutes, filtered, byhour, byminute) {
		if (filtered) this.minute += Math.floor((1439 - (this.hour * 60 + this.minute)) / minutes) * minutes;
		for (;;) {
			this.minute += minutes;
			var _a = divmod(this.minute, 60), hourDiv = _a.div, minuteMod = _a.mod;
			if (hourDiv) {
				this.minute = minuteMod;
				this.addHours(hourDiv, false, byhour);
			}
			if ((empty(byhour) || includes(byhour, this.hour)) && (empty(byminute) || includes(byminute, this.minute))) break;
		}
	};
	DateTime.prototype.addSeconds = function(seconds, filtered, byhour, byminute, bysecond) {
		if (filtered) this.second += Math.floor((86399 - (this.hour * 3600 + this.minute * 60 + this.second)) / seconds) * seconds;
		for (;;) {
			this.second += seconds;
			var _a = divmod(this.second, 60), minuteDiv = _a.div, secondMod = _a.mod;
			if (minuteDiv) {
				this.second = secondMod;
				this.addMinutes(minuteDiv, false, byhour, byminute);
			}
			if ((empty(byhour) || includes(byhour, this.hour)) && (empty(byminute) || includes(byminute, this.minute)) && (empty(bysecond) || includes(bysecond, this.second))) break;
		}
	};
	DateTime.prototype.fixDay = function() {
		if (this.day <= 28) return;
		var daysinmonth = monthRange(this.year, this.month - 1)[1];
		if (this.day <= daysinmonth) return;
		while (this.day > daysinmonth) {
			this.day -= daysinmonth;
			++this.month;
			if (this.month === 13) {
				this.month = 1;
				++this.year;
				if (this.year > 9999) return;
			}
			daysinmonth = monthRange(this.year, this.month - 1)[1];
		}
	};
	DateTime.prototype.add = function(options, filtered) {
		var freq = options.freq, interval = options.interval, wkst = options.wkst, byhour = options.byhour, byminute = options.byminute, bysecond = options.bysecond;
		switch (freq) {
			case Frequency.YEARLY: return this.addYears(interval);
			case Frequency.MONTHLY: return this.addMonths(interval);
			case Frequency.WEEKLY: return this.addWeekly(interval, wkst);
			case Frequency.DAILY: return this.addDaily(interval);
			case Frequency.HOURLY: return this.addHours(interval, filtered, byhour);
			case Frequency.MINUTELY: return this.addMinutes(interval, filtered, byhour, byminute);
			case Frequency.SECONDLY: return this.addSeconds(interval, filtered, byhour, byminute, bysecond);
		}
	};
	return DateTime;
}(Time);
// ../dsh-rust-port-checks/original-841f76d/node_modules/.pnpm/rrule@2.8.1/node_modules/rrule/dist/esm/parseoptions.js
function initializeOptions$1(options) {
	var invalid = [];
	var keys = Object.keys(options);
	for (var _i = 0, keys_1 = keys; _i < keys_1.length; _i++) {
		var key = keys_1[_i];
		if (!includes(defaultKeys, key)) invalid.push(key);
		if (isDate(options[key]) && !isValidDate(options[key])) invalid.push(key);
	}
	if (invalid.length) throw new Error("Invalid options: " + invalid.join(", "));
	return __assign({}, options);
}
function parseOptions(options) {
	var opts = __assign(__assign({}, DEFAULT_OPTIONS$1), initializeOptions$1(options));
	if (isPresent(opts.byeaster)) opts.freq = RRule$1.YEARLY;
	if (!(isPresent(opts.freq) && RRule$1.FREQUENCIES[opts.freq])) throw new Error("Invalid frequency: ".concat(opts.freq, " ").concat(options.freq));
	if (!opts.dtstart) opts.dtstart = new Date((/* @__PURE__ */ new Date()).setMilliseconds(0));
	if (!isPresent(opts.wkst)) opts.wkst = RRule$1.MO.weekday;
	else if (isNumber(opts.wkst)) {} else opts.wkst = opts.wkst.weekday;
	if (isPresent(opts.bysetpos)) {
		if (isNumber(opts.bysetpos)) opts.bysetpos = [opts.bysetpos];
		for (var i = 0; i < opts.bysetpos.length; i++) {
			var v = opts.bysetpos[i];
			if (v === 0 || !(v >= -366 && v <= 366)) throw new Error("bysetpos must be between 1 and 366, or between -366 and -1");
		}
	}
	if (!(Boolean(opts.byweekno) || notEmpty(opts.byweekno) || notEmpty(opts.byyearday) || Boolean(opts.bymonthday) || notEmpty(opts.bymonthday) || isPresent(opts.byweekday) || isPresent(opts.byeaster))) switch (opts.freq) {
		case RRule$1.YEARLY:
			if (!opts.bymonth) opts.bymonth = opts.dtstart.getUTCMonth() + 1;
			opts.bymonthday = opts.dtstart.getUTCDate();
			break;
		case RRule$1.MONTHLY:
			opts.bymonthday = opts.dtstart.getUTCDate();
			break;
		case RRule$1.WEEKLY: opts.byweekday = [getWeekday(opts.dtstart)];
	}
	if (isPresent(opts.bymonth) && !isArray(opts.bymonth)) opts.bymonth = [opts.bymonth];
	if (isPresent(opts.byyearday) && !isArray(opts.byyearday) && isNumber(opts.byyearday)) opts.byyearday = [opts.byyearday];
	if (!isPresent(opts.bymonthday)) {
		opts.bymonthday = [];
		opts.bynmonthday = [];
	} else if (isArray(opts.bymonthday)) {
		var bymonthday = [];
		var bynmonthday = [];
		for (var i = 0; i < opts.bymonthday.length; i++) {
			var v = opts.bymonthday[i];
			if (v > 0) bymonthday.push(v);
			else if (v < 0) bynmonthday.push(v);
		}
		opts.bymonthday = bymonthday;
		opts.bynmonthday = bynmonthday;
	} else if (opts.bymonthday < 0) {
		opts.bynmonthday = [opts.bymonthday];
		opts.bymonthday = [];
	} else {
		opts.bynmonthday = [];
		opts.bymonthday = [opts.bymonthday];
	}
	if (isPresent(opts.byweekno) && !isArray(opts.byweekno)) opts.byweekno = [opts.byweekno];
	if (!isPresent(opts.byweekday)) opts.bynweekday = null;
	else if (isNumber(opts.byweekday)) {
		opts.byweekday = [opts.byweekday];
		opts.bynweekday = null;
	} else if (isWeekdayStr(opts.byweekday)) {
		opts.byweekday = [Weekday.fromStr(opts.byweekday).weekday];
		opts.bynweekday = null;
	} else if (opts.byweekday instanceof Weekday) {
		if (!opts.byweekday.n || opts.freq > RRule$1.MONTHLY) {
			opts.byweekday = [opts.byweekday.weekday];
			opts.bynweekday = null;
		} else {
			opts.bynweekday = [[opts.byweekday.weekday, opts.byweekday.n]];
			opts.byweekday = null;
		}
	} else {
		var byweekday = [];
		var bynweekday = [];
		for (var i = 0; i < opts.byweekday.length; i++) {
			var wday = opts.byweekday[i];
			if (isNumber(wday)) {
				byweekday.push(wday);
				continue;
			} else if (isWeekdayStr(wday)) {
				byweekday.push(Weekday.fromStr(wday).weekday);
				continue;
			}
			if (!wday.n || opts.freq > RRule$1.MONTHLY) byweekday.push(wday.weekday);
			else bynweekday.push([wday.weekday, wday.n]);
		}
		opts.byweekday = notEmpty(byweekday) ? byweekday : null;
		opts.bynweekday = notEmpty(bynweekday) ? bynweekday : null;
	}
	if (!isPresent(opts.byhour)) opts.byhour = opts.freq < RRule$1.HOURLY ? [opts.dtstart.getUTCHours()] : null;
	else if (isNumber(opts.byhour)) opts.byhour = [opts.byhour];
	if (!isPresent(opts.byminute)) opts.byminute = opts.freq < RRule$1.MINUTELY ? [opts.dtstart.getUTCMinutes()] : null;
	else if (isNumber(opts.byminute)) opts.byminute = [opts.byminute];
	if (!isPresent(opts.bysecond)) opts.bysecond = opts.freq < RRule$1.SECONDLY ? [opts.dtstart.getUTCSeconds()] : null;
	else if (isNumber(opts.bysecond)) opts.bysecond = [opts.bysecond];
	return { parsedOptions: opts };
}
function buildTimeset(opts) {
	var millisecondModulo = opts.dtstart.getTime() % 1e3;
	if (!freqIsDailyOrGreater(opts.freq)) return [];
	var timeset = [];
	opts.byhour.forEach(function(hour) {
		opts.byminute.forEach(function(minute) {
			opts.bysecond.forEach(function(second) {
				timeset.push(new Time(hour, minute, second, millisecondModulo));
			});
		});
	});
	return timeset;
}
// ../dsh-rust-port-checks/original-841f76d/node_modules/.pnpm/rrule@2.8.1/node_modules/rrule/dist/esm/parsestring.js
function parseString(rfcString) {
	var options = rfcString.split("\n").map(parseLine).filter(function(x) {
		return x !== null;
	});
	return __assign(__assign({}, options[0]), options[1]);
}
function parseDtstart(line) {
	var options = {};
	var dtstartWithZone = /DTSTART(?:;TZID=([^:=]+?))?(?::|=)([^;\s]+)/i.exec(line);
	if (!dtstartWithZone) return options;
	var tzid = dtstartWithZone[1], dtstart = dtstartWithZone[2];
	if (tzid) options.tzid = tzid;
	options.dtstart = untilStringToDate(dtstart);
	return options;
}
function parseLine(rfcString) {
	rfcString = rfcString.replace(/^\s+|\s+$/, "");
	if (!rfcString.length) return null;
	var header = /^([A-Z]+?)[:;]/.exec(rfcString.toUpperCase());
	if (!header) return parseRrule(rfcString);
	var key = header[1];
	switch (key.toUpperCase()) {
		case "RRULE":
		case "EXRULE": return parseRrule(rfcString);
		case "DTSTART": return parseDtstart(rfcString);
		default: throw new Error("Unsupported RFC prop ".concat(key, " in ").concat(rfcString));
	}
}
function parseRrule(line) {
	var options = parseDtstart(line.replace(/^RRULE:/i, ""));
	line.replace(/^(?:RRULE|EXRULE):/i, "").split(";").forEach(function(attr) {
		var _a = attr.split("="), key = _a[0], value = _a[1];
		switch (key.toUpperCase()) {
			case "FREQ":
				options.freq = Frequency[value.toUpperCase()];
				break;
			case "WKST":
				options.wkst = Days[value.toUpperCase()];
				break;
			case "COUNT":
			case "INTERVAL":
			case "BYSETPOS":
			case "BYMONTH":
			case "BYMONTHDAY":
			case "BYYEARDAY":
			case "BYWEEKNO":
			case "BYHOUR":
			case "BYMINUTE":
			case "BYSECOND":
				var num = parseNumber(value);
				var optionKey = key.toLowerCase();
				options[optionKey] = num;
				break;
			case "BYWEEKDAY":
			case "BYDAY":
				options.byweekday = parseWeekday(value);
				break;
			case "DTSTART":
			case "TZID":
				var dtstart = parseDtstart(line);
				options.tzid = dtstart.tzid;
				options.dtstart = dtstart.dtstart;
				break;
			case "UNTIL":
				options.until = untilStringToDate(value);
				break;
			case "BYEASTER":
				options.byeaster = Number(value);
				break;
			default: throw new Error("Unknown RRULE property '" + key + "'");
		}
	});
	return options;
}
function parseNumber(value) {
	if (value.indexOf(",") !== -1) return value.split(",").map(parseIndividualNumber);
	return parseIndividualNumber(value);
}
function parseIndividualNumber(value) {
	if (/^[+-]?\d+$/.test(value)) return Number(value);
	return value;
}
function parseWeekday(value) {
	return value.split(",").map(function(day) {
		if (day.length === 2) return Days[day];
		var parts = day.match(/^([+-]?\d{1,2})([A-Z]{2})$/);
		if (!parts || parts.length < 3) throw new SyntaxError("Invalid weekday string: ".concat(day));
		var n = Number(parts[1]);
		return new Weekday(Days[parts[2]].weekday, n);
	});
}
// ../dsh-rust-port-checks/original-841f76d/node_modules/.pnpm/rrule@2.8.1/node_modules/rrule/dist/esm/datewithzone.js
var DateWithZone = function() {
	function DateWithZone(date, tzid) {
		if (isNaN(date.getTime())) throw new RangeError("Invalid date passed to DateWithZone");
		this.date = date;
		this.tzid = tzid;
	}
	Object.defineProperty(DateWithZone.prototype, "isUTC", {
		get: function() {
			return !this.tzid || this.tzid.toUpperCase() === "UTC";
		},
		enumerable: false,
		configurable: true
	});
	DateWithZone.prototype.toString = function() {
		var datestr = timeToUntilString(this.date.getTime(), this.isUTC);
		if (!this.isUTC) return ";TZID=".concat(this.tzid, ":").concat(datestr);
		return ":".concat(datestr);
	};
	DateWithZone.prototype.getTime = function() {
		return this.date.getTime();
	};
	DateWithZone.prototype.rezonedDate = function() {
		if (this.isUTC) return this.date;
		return dateInTimeZone(this.date, this.tzid);
	};
	return DateWithZone;
}();
// ../dsh-rust-port-checks/original-841f76d/node_modules/.pnpm/rrule@2.8.1/node_modules/rrule/dist/esm/optionstostring.js
function optionsToString(options) {
	var rrule = [];
	var dtstart = "";
	var keys = Object.keys(options);
	var defaultKeys = Object.keys(DEFAULT_OPTIONS$1);
	for (var i = 0; i < keys.length; i++) {
		if (keys[i] === "tzid") continue;
		if (!includes(defaultKeys, keys[i])) continue;
		var key = keys[i].toUpperCase();
		var value = options[keys[i]];
		var outValue = "";
		if (!isPresent(value) || isArray(value) && !value.length) continue;
		switch (key) {
			case "FREQ":
				outValue = RRule$1.FREQUENCIES[options.freq];
				break;
			case "WKST":
				if (isNumber(value)) outValue = new Weekday(value).toString();
				else outValue = value.toString();
				break;
			case "BYWEEKDAY":
				key = "BYDAY";
				outValue = toArray(value).map(function(wday) {
					if (wday instanceof Weekday) return wday;
					if (isArray(wday)) return new Weekday(wday[0], wday[1]);
					return new Weekday(wday);
				}).toString();
				break;
			case "DTSTART":
				dtstart = buildDtstart(value, options.tzid);
				break;
			case "UNTIL":
				outValue = timeToUntilString(value, !options.tzid);
				break;
			default: if (isArray(value)) {
				var strValues = [];
				for (var j = 0; j < value.length; j++) strValues[j] = String(value[j]);
				outValue = strValues.toString();
			} else outValue = String(value);
		}
		if (outValue) rrule.push([key, outValue]);
	}
	var rules = rrule.map(function(_a) {
		var key = _a[0], value = _a[1];
		return "".concat(key, "=").concat(value.toString());
	}).join(";");
	var ruleString = "";
	if (rules !== "") ruleString = "RRULE:".concat(rules);
	return [dtstart, ruleString].filter(function(x) {
		return !!x;
	}).join("\n");
}
function buildDtstart(dtstart, tzid) {
	if (!dtstart) return "";
	return "DTSTART" + new DateWithZone(new Date(dtstart), tzid).toString();
}
// ../dsh-rust-port-checks/original-841f76d/node_modules/.pnpm/rrule@2.8.1/node_modules/rrule/dist/esm/cache.js
function argsMatch(left, right) {
	if (Array.isArray(left)) {
		if (!Array.isArray(right)) return false;
		if (left.length !== right.length) return false;
		return left.every(function(date, i) {
			return date.getTime() === right[i].getTime();
		});
	}
	if (left instanceof Date) return right instanceof Date && left.getTime() === right.getTime();
	return left === right;
}
var Cache = function() {
	function Cache() {
		this.all = false;
		this.before = [];
		this.after = [];
		this.between = [];
	}
	/**
	* @param {String} what - all/before/after/between
	* @param {Array,Date} value - an array of dates, one date, or null
	* @param {Object?} args - _iter arguments
	*/
	Cache.prototype._cacheAdd = function(what, value, args) {
		if (value) value = value instanceof Date ? clone(value) : cloneDates(value);
		if (what === "all") this.all = value;
		else {
			args._value = value;
			this[what].push(args);
		}
	};
	/**
	* @return false - not in the cache
	* @return null  - cached, but zero occurrences (before/after)
	* @return Date  - cached (before/after)
	* @return []    - cached, but zero occurrences (all/between)
	* @return [Date1, DateN] - cached (all/between)
	*/
	Cache.prototype._cacheGet = function(what, args) {
		var cached = false;
		var argsKeys = args ? Object.keys(args) : [];
		var findCacheDiff = function(item) {
			for (var i = 0; i < argsKeys.length; i++) {
				var key = argsKeys[i];
				if (!argsMatch(args[key], item[key])) return true;
			}
			return false;
		};
		var cachedObject = this[what];
		if (what === "all") cached = this.all;
		else if (isArray(cachedObject)) for (var i = 0; i < cachedObject.length; i++) {
			var item = cachedObject[i];
			if (argsKeys.length && findCacheDiff(item)) continue;
			cached = item._value;
			break;
		}
		if (!cached && this.all) {
			var iterResult = new IterResult(what, args);
			for (var i = 0; i < this.all.length; i++) if (!iterResult.accept(this.all[i])) break;
			cached = iterResult.getValue();
			this._cacheAdd(what, cached, args);
		}
		return isArray(cached) ? cloneDates(cached) : cached instanceof Date ? clone(cached) : cached;
	};
	return Cache;
}();
// ../dsh-rust-port-checks/original-841f76d/node_modules/.pnpm/rrule@2.8.1/node_modules/rrule/dist/esm/masks.js
var M365MASK = __spreadArray(__spreadArray(__spreadArray(__spreadArray(__spreadArray(__spreadArray(__spreadArray(__spreadArray(__spreadArray(__spreadArray(__spreadArray(__spreadArray(__spreadArray([], repeat(1, 31), true), repeat(2, 28), true), repeat(3, 31), true), repeat(4, 30), true), repeat(5, 31), true), repeat(6, 30), true), repeat(7, 31), true), repeat(8, 31), true), repeat(9, 30), true), repeat(10, 31), true), repeat(11, 30), true), repeat(12, 31), true), repeat(1, 7), true);
var M366MASK = __spreadArray(__spreadArray(__spreadArray(__spreadArray(__spreadArray(__spreadArray(__spreadArray(__spreadArray(__spreadArray(__spreadArray(__spreadArray(__spreadArray(__spreadArray([], repeat(1, 31), true), repeat(2, 29), true), repeat(3, 31), true), repeat(4, 30), true), repeat(5, 31), true), repeat(6, 30), true), repeat(7, 31), true), repeat(8, 31), true), repeat(9, 30), true), repeat(10, 31), true), repeat(11, 30), true), repeat(12, 31), true), repeat(1, 7), true);
var M28 = range(1, 29);
var M29 = range(1, 30);
var M30 = range(1, 31);
var M31 = range(1, 32);
var MDAY366MASK = __spreadArray(__spreadArray(__spreadArray(__spreadArray(__spreadArray(__spreadArray(__spreadArray(__spreadArray(__spreadArray(__spreadArray(__spreadArray(__spreadArray(__spreadArray([], M31, true), M29, true), M31, true), M30, true), M31, true), M30, true), M31, true), M31, true), M30, true), M31, true), M30, true), M31, true), M31.slice(0, 7), true);
var MDAY365MASK = __spreadArray(__spreadArray(__spreadArray(__spreadArray(__spreadArray(__spreadArray(__spreadArray(__spreadArray(__spreadArray(__spreadArray(__spreadArray(__spreadArray(__spreadArray([], M31, true), M28, true), M31, true), M30, true), M31, true), M30, true), M31, true), M31, true), M30, true), M31, true), M30, true), M31, true), M31.slice(0, 7), true);
var NM28 = range(-28, 0);
var NM29 = range(-29, 0);
var NM30 = range(-30, 0);
var NM31 = range(-31, 0);
var NMDAY366MASK = __spreadArray(__spreadArray(__spreadArray(__spreadArray(__spreadArray(__spreadArray(__spreadArray(__spreadArray(__spreadArray(__spreadArray(__spreadArray(__spreadArray(__spreadArray([], NM31, true), NM29, true), NM31, true), NM30, true), NM31, true), NM30, true), NM31, true), NM31, true), NM30, true), NM31, true), NM30, true), NM31, true), NM31.slice(0, 7), true);
var NMDAY365MASK = __spreadArray(__spreadArray(__spreadArray(__spreadArray(__spreadArray(__spreadArray(__spreadArray(__spreadArray(__spreadArray(__spreadArray(__spreadArray(__spreadArray(__spreadArray([], NM31, true), NM28, true), NM31, true), NM30, true), NM31, true), NM30, true), NM31, true), NM31, true), NM30, true), NM31, true), NM30, true), NM31, true), NM31.slice(0, 7), true);
var M366RANGE = [
	0,
	31,
	60,
	91,
	121,
	152,
	182,
	213,
	244,
	274,
	305,
	335,
	366
];
var M365RANGE = [
	0,
	31,
	59,
	90,
	120,
	151,
	181,
	212,
	243,
	273,
	304,
	334,
	365
];
var WDAYMASK = (function() {
	var wdaymask = [];
	for (var i = 0; i < 55; i++) wdaymask = wdaymask.concat(range(7));
	return wdaymask;
})();
// ../dsh-rust-port-checks/original-841f76d/node_modules/.pnpm/rrule@2.8.1/node_modules/rrule/dist/esm/iterinfo/yearinfo.js
function rebuildYear(year, options) {
	var firstyday = datetime(year, 1, 1);
	var yearlen = isLeapYear(year) ? 366 : 365;
	var nextyearlen = isLeapYear(year + 1) ? 366 : 365;
	var yearordinal = toOrdinal(firstyday);
	var yearweekday = getWeekday(firstyday);
	var result = __assign(__assign({
		yearlen,
		nextyearlen,
		yearordinal,
		yearweekday
	}, baseYearMasks(year)), { wnomask: null });
	if (empty(options.byweekno)) return result;
	result.wnomask = repeat(0, yearlen + 7);
	var firstwkst;
	var wyearlen;
	var no1wkst = firstwkst = pymod(7 - yearweekday + options.wkst, 7);
	if (no1wkst >= 4) {
		no1wkst = 0;
		wyearlen = result.yearlen + pymod(yearweekday - options.wkst, 7);
	} else wyearlen = yearlen - no1wkst;
	var div = Math.floor(wyearlen / 7);
	var mod = pymod(wyearlen, 7);
	var numweeks = Math.floor(div + mod / 4);
	for (var j = 0; j < options.byweekno.length; j++) {
		var n = options.byweekno[j];
		if (n < 0) n += numweeks + 1;
		if (!(n > 0 && n <= numweeks)) continue;
		var i = void 0;
		if (n > 1) {
			i = no1wkst + (n - 1) * 7;
			if (no1wkst !== firstwkst) i -= 7 - firstwkst;
		} else i = no1wkst;
		for (var k = 0; k < 7; k++) {
			result.wnomask[i] = 1;
			i++;
			if (result.wdaymask[i] === options.wkst) break;
		}
	}
	if (includes(options.byweekno, 1)) {
		var i = no1wkst + numweeks * 7;
		if (no1wkst !== firstwkst) i -= 7 - firstwkst;
		if (i < yearlen) for (var j = 0; j < 7; j++) {
			result.wnomask[i] = 1;
			i += 1;
			if (result.wdaymask[i] === options.wkst) break;
		}
	}
	if (no1wkst) {
		var lnumweeks = void 0;
		if (!includes(options.byweekno, -1)) {
			var lyearweekday = getWeekday(datetime(year - 1, 1, 1));
			var lno1wkst = pymod(7 - lyearweekday.valueOf() + options.wkst, 7);
			var lyearlen = isLeapYear(year - 1) ? 366 : 365;
			var weekst = void 0;
			if (lno1wkst >= 4) {
				lno1wkst = 0;
				weekst = lyearlen + pymod(lyearweekday - options.wkst, 7);
			} else weekst = yearlen - no1wkst;
			lnumweeks = Math.floor(52 + pymod(weekst, 7) / 4);
		} else lnumweeks = -1;
		if (includes(options.byweekno, lnumweeks)) for (var i = 0; i < no1wkst; i++) result.wnomask[i] = 1;
	}
	return result;
}
function baseYearMasks(year) {
	var yearlen = isLeapYear(year) ? 366 : 365;
	var wday = getWeekday(datetime(year, 1, 1));
	if (yearlen === 365) return {
		mmask: M365MASK,
		mdaymask: MDAY365MASK,
		nmdaymask: NMDAY365MASK,
		wdaymask: WDAYMASK.slice(wday),
		mrange: M365RANGE
	};
	return {
		mmask: M366MASK,
		mdaymask: MDAY366MASK,
		nmdaymask: NMDAY366MASK,
		wdaymask: WDAYMASK.slice(wday),
		mrange: M366RANGE
	};
}
// ../dsh-rust-port-checks/original-841f76d/node_modules/.pnpm/rrule@2.8.1/node_modules/rrule/dist/esm/iterinfo/monthinfo.js
function rebuildMonth(year, month, yearlen, mrange, wdaymask, options) {
	var result = {
		lastyear: year,
		lastmonth: month,
		nwdaymask: []
	};
	var ranges = [];
	if (options.freq === RRule$1.YEARLY) {
		if (empty(options.bymonth)) ranges = [[0, yearlen]];
		else for (var j = 0; j < options.bymonth.length; j++) {
			month = options.bymonth[j];
			ranges.push(mrange.slice(month - 1, month + 1));
		}
	} else if (options.freq === RRule$1.MONTHLY) ranges = [mrange.slice(month - 1, month + 1)];
	if (empty(ranges)) return result;
	result.nwdaymask = repeat(0, yearlen);
	for (var j = 0; j < ranges.length; j++) {
		var rang = ranges[j];
		var first = rang[0];
		var last = rang[1] - 1;
		for (var k = 0; k < options.bynweekday.length; k++) {
			var i = void 0;
			var _a = options.bynweekday[k], wday = _a[0], n = _a[1];
			if (n < 0) {
				i = last + (n + 1) * 7;
				i -= pymod(wdaymask[i] - wday, 7);
			} else {
				i = first + (n - 1) * 7;
				i += pymod(7 - wdaymask[i] + wday, 7);
			}
			if (first <= i && i <= last) result.nwdaymask[i] = 1;
		}
	}
	return result;
}
// ../dsh-rust-port-checks/original-841f76d/node_modules/.pnpm/rrule@2.8.1/node_modules/rrule/dist/esm/iterinfo/easter.js
function easter(y, offset) {
	if (offset === void 0) offset = 0;
	var a = y % 19;
	var b = Math.floor(y / 100);
	var c = y % 100;
	var d = Math.floor(b / 4);
	var e = b % 4;
	var f = Math.floor((b + 8) / 25);
	var g = Math.floor((b - f + 1) / 3);
	var h = Math.floor(19 * a + b - d - g + 15) % 30;
	var i = Math.floor(c / 4);
	var k = c % 4;
	var l = Math.floor(32 + 2 * e + 2 * i - h - k) % 7;
	var m = Math.floor((a + 11 * h + 22 * l) / 451);
	var month = Math.floor((h + l - 7 * m + 114) / 31);
	var day = (h + l - 7 * m + 114) % 31 + 1;
	var date = Date.UTC(y, month - 1, day + offset);
	return [Math.ceil((date - Date.UTC(y, 0, 1)) / 864e5)];
}
// ../dsh-rust-port-checks/original-841f76d/node_modules/.pnpm/rrule@2.8.1/node_modules/rrule/dist/esm/iterinfo/index.js
var Iterinfo = function() {
	function Iterinfo(options) {
		this.options = options;
	}
	Iterinfo.prototype.rebuild = function(year, month) {
		var options = this.options;
		if (year !== this.lastyear) this.yearinfo = rebuildYear(year, options);
		if (notEmpty(options.bynweekday) && (month !== this.lastmonth || year !== this.lastyear)) {
			var _a = this.yearinfo, yearlen = _a.yearlen, mrange = _a.mrange, wdaymask = _a.wdaymask;
			this.monthinfo = rebuildMonth(year, month, yearlen, mrange, wdaymask, options);
		}
		if (isPresent(options.byeaster)) this.eastermask = easter(year, options.byeaster);
	};
	Object.defineProperty(Iterinfo.prototype, "lastyear", {
		get: function() {
			return this.monthinfo ? this.monthinfo.lastyear : null;
		},
		enumerable: false,
		configurable: true
	});
	Object.defineProperty(Iterinfo.prototype, "lastmonth", {
		get: function() {
			return this.monthinfo ? this.monthinfo.lastmonth : null;
		},
		enumerable: false,
		configurable: true
	});
	Object.defineProperty(Iterinfo.prototype, "yearlen", {
		get: function() {
			return this.yearinfo.yearlen;
		},
		enumerable: false,
		configurable: true
	});
	Object.defineProperty(Iterinfo.prototype, "yearordinal", {
		get: function() {
			return this.yearinfo.yearordinal;
		},
		enumerable: false,
		configurable: true
	});
	Object.defineProperty(Iterinfo.prototype, "mrange", {
		get: function() {
			return this.yearinfo.mrange;
		},
		enumerable: false,
		configurable: true
	});
	Object.defineProperty(Iterinfo.prototype, "wdaymask", {
		get: function() {
			return this.yearinfo.wdaymask;
		},
		enumerable: false,
		configurable: true
	});
	Object.defineProperty(Iterinfo.prototype, "mmask", {
		get: function() {
			return this.yearinfo.mmask;
		},
		enumerable: false,
		configurable: true
	});
	Object.defineProperty(Iterinfo.prototype, "wnomask", {
		get: function() {
			return this.yearinfo.wnomask;
		},
		enumerable: false,
		configurable: true
	});
	Object.defineProperty(Iterinfo.prototype, "nwdaymask", {
		get: function() {
			return this.monthinfo ? this.monthinfo.nwdaymask : [];
		},
		enumerable: false,
		configurable: true
	});
	Object.defineProperty(Iterinfo.prototype, "nextyearlen", {
		get: function() {
			return this.yearinfo.nextyearlen;
		},
		enumerable: false,
		configurable: true
	});
	Object.defineProperty(Iterinfo.prototype, "mdaymask", {
		get: function() {
			return this.yearinfo.mdaymask;
		},
		enumerable: false,
		configurable: true
	});
	Object.defineProperty(Iterinfo.prototype, "nmdaymask", {
		get: function() {
			return this.yearinfo.nmdaymask;
		},
		enumerable: false,
		configurable: true
	});
	Iterinfo.prototype.ydayset = function() {
		return [
			range(this.yearlen),
			0,
			this.yearlen
		];
	};
	Iterinfo.prototype.mdayset = function(_, month) {
		var start = this.mrange[month - 1];
		var end = this.mrange[month];
		var set = repeat(null, this.yearlen);
		for (var i = start; i < end; i++) set[i] = i;
		return [
			set,
			start,
			end
		];
	};
	Iterinfo.prototype.wdayset = function(year, month, day) {
		var set = repeat(null, this.yearlen + 7);
		var i = toOrdinal(datetime(year, month, day)) - this.yearordinal;
		var start = i;
		for (var j = 0; j < 7; j++) {
			set[i] = i;
			++i;
			if (this.wdaymask[i] === this.options.wkst) break;
		}
		return [
			set,
			start,
			i
		];
	};
	Iterinfo.prototype.ddayset = function(year, month, day) {
		var set = repeat(null, this.yearlen);
		var i = toOrdinal(datetime(year, month, day)) - this.yearordinal;
		set[i] = i;
		return [
			set,
			i,
			i + 1
		];
	};
	Iterinfo.prototype.htimeset = function(hour, _, second, millisecond) {
		var _this = this;
		var set = [];
		this.options.byminute.forEach(function(minute) {
			set = set.concat(_this.mtimeset(hour, minute, second, millisecond));
		});
		sort(set);
		return set;
	};
	Iterinfo.prototype.mtimeset = function(hour, minute, _, millisecond) {
		var set = this.options.bysecond.map(function(second) {
			return new Time(hour, minute, second, millisecond);
		});
		sort(set);
		return set;
	};
	Iterinfo.prototype.stimeset = function(hour, minute, second, millisecond) {
		return [new Time(hour, minute, second, millisecond)];
	};
	Iterinfo.prototype.getdayset = function(freq) {
		switch (freq) {
			case Frequency.YEARLY: return this.ydayset.bind(this);
			case Frequency.MONTHLY: return this.mdayset.bind(this);
			case Frequency.WEEKLY: return this.wdayset.bind(this);
			case Frequency.DAILY: return this.ddayset.bind(this);
			default: return this.ddayset.bind(this);
		}
	};
	Iterinfo.prototype.gettimeset = function(freq) {
		switch (freq) {
			case Frequency.HOURLY: return this.htimeset.bind(this);
			case Frequency.MINUTELY: return this.mtimeset.bind(this);
			case Frequency.SECONDLY: return this.stimeset.bind(this);
		}
	};
	return Iterinfo;
}();
// ../dsh-rust-port-checks/original-841f76d/node_modules/.pnpm/rrule@2.8.1/node_modules/rrule/dist/esm/iter/poslist.js
function buildPoslist(bysetpos, timeset, start, end, ii, dayset) {
	var poslist = [];
	for (var j = 0; j < bysetpos.length; j++) {
		var daypos = void 0;
		var timepos = void 0;
		var pos = bysetpos[j];
		if (pos < 0) {
			daypos = Math.floor(pos / timeset.length);
			timepos = pymod(pos, timeset.length);
		} else {
			daypos = Math.floor((pos - 1) / timeset.length);
			timepos = pymod(pos - 1, timeset.length);
		}
		var tmp = [];
		for (var k = start; k < end; k++) {
			var val = dayset[k];
			if (!isPresent(val)) continue;
			tmp.push(val);
		}
		var i = void 0;
		if (daypos < 0) i = tmp.slice(daypos)[0];
		else i = tmp[daypos];
		var time = timeset[timepos];
		var res = combine(fromOrdinal(ii.yearordinal + i), time);
		if (!includes(poslist, res)) poslist.push(res);
	}
	sort(poslist);
	return poslist;
}
// ../dsh-rust-port-checks/original-841f76d/node_modules/.pnpm/rrule@2.8.1/node_modules/rrule/dist/esm/iter/index.js
function iter(iterResult, options) {
	var dtstart = options.dtstart, freq = options.freq, interval = options.interval, until = options.until, bysetpos = options.bysetpos;
	var count = options.count;
	if (count === 0 || interval === 0) return emitResult(iterResult);
	var counterDate = DateTime.fromDate(dtstart);
	var ii = new Iterinfo(options);
	ii.rebuild(counterDate.year, counterDate.month);
	var timeset = makeTimeset(ii, counterDate, options);
	for (;;) {
		var _a = ii.getdayset(freq)(counterDate.year, counterDate.month, counterDate.day), dayset = _a[0], start = _a[1], end = _a[2];
		var filtered = removeFilteredDays(dayset, start, end, ii, options);
		if (notEmpty(bysetpos)) {
			var poslist = buildPoslist(bysetpos, timeset, start, end, ii, dayset);
			for (var j = 0; j < poslist.length; j++) {
				var res = poslist[j];
				if (until && res > until) return emitResult(iterResult);
				if (res >= dtstart) {
					var rezonedDate = rezoneIfNeeded(res, options);
					if (!iterResult.accept(rezonedDate)) return emitResult(iterResult);
					if (count) {
						--count;
						if (!count) return emitResult(iterResult);
					}
				}
			}
		} else for (var j = start; j < end; j++) {
			var currentDay = dayset[j];
			if (!isPresent(currentDay)) continue;
			var date = fromOrdinal(ii.yearordinal + currentDay);
			for (var k = 0; k < timeset.length; k++) {
				var res = combine(date, timeset[k]);
				if (until && res > until) return emitResult(iterResult);
				if (res >= dtstart) {
					var rezonedDate = rezoneIfNeeded(res, options);
					if (!iterResult.accept(rezonedDate)) return emitResult(iterResult);
					if (count) {
						--count;
						if (!count) return emitResult(iterResult);
					}
				}
			}
		}
		if (options.interval === 0) return emitResult(iterResult);
		counterDate.add(options, filtered);
		if (counterDate.year > 9999) return emitResult(iterResult);
		if (!freqIsDailyOrGreater(freq)) timeset = ii.gettimeset(freq)(counterDate.hour, counterDate.minute, counterDate.second, 0);
		ii.rebuild(counterDate.year, counterDate.month);
	}
}
function isFiltered(ii, currentDay, options) {
	var bymonth = options.bymonth, byweekno = options.byweekno, byweekday = options.byweekday, byeaster = options.byeaster, bymonthday = options.bymonthday, bynmonthday = options.bynmonthday, byyearday = options.byyearday;
	return notEmpty(bymonth) && !includes(bymonth, ii.mmask[currentDay]) || notEmpty(byweekno) && !ii.wnomask[currentDay] || notEmpty(byweekday) && !includes(byweekday, ii.wdaymask[currentDay]) || notEmpty(ii.nwdaymask) && !ii.nwdaymask[currentDay] || byeaster !== null && !includes(ii.eastermask, currentDay) || (notEmpty(bymonthday) || notEmpty(bynmonthday)) && !includes(bymonthday, ii.mdaymask[currentDay]) && !includes(bynmonthday, ii.nmdaymask[currentDay]) || notEmpty(byyearday) && (currentDay < ii.yearlen && !includes(byyearday, currentDay + 1) && !includes(byyearday, -ii.yearlen + currentDay) || currentDay >= ii.yearlen && !includes(byyearday, currentDay + 1 - ii.yearlen) && !includes(byyearday, -ii.nextyearlen + currentDay - ii.yearlen));
}
function rezoneIfNeeded(date, options) {
	return new DateWithZone(date, options.tzid).rezonedDate();
}
function emitResult(iterResult) {
	return iterResult.getValue();
}
function removeFilteredDays(dayset, start, end, ii, options) {
	var filtered = false;
	for (var dayCounter = start; dayCounter < end; dayCounter++) {
		var currentDay = dayset[dayCounter];
		filtered = isFiltered(ii, currentDay, options);
		if (filtered) dayset[currentDay] = null;
	}
	return filtered;
}
function makeTimeset(ii, counterDate, options) {
	var freq = options.freq, byhour = options.byhour, byminute = options.byminute, bysecond = options.bysecond;
	if (freqIsDailyOrGreater(freq)) return buildTimeset(options);
	if (freq >= RRule$1.HOURLY && notEmpty(byhour) && !includes(byhour, counterDate.hour) || freq >= RRule$1.MINUTELY && notEmpty(byminute) && !includes(byminute, counterDate.minute) || freq >= RRule$1.SECONDLY && notEmpty(bysecond) && !includes(bysecond, counterDate.second)) return [];
	return ii.gettimeset(freq)(counterDate.hour, counterDate.minute, counterDate.second, counterDate.millisecond);
}
// ../dsh-rust-port-checks/original-841f76d/node_modules/.pnpm/rrule@2.8.1/node_modules/rrule/dist/esm/rrule.js
var Days = {
	MO: new Weekday(0),
	TU: new Weekday(1),
	WE: new Weekday(2),
	TH: new Weekday(3),
	FR: new Weekday(4),
	SA: new Weekday(5),
	SU: new Weekday(6)
};
var DEFAULT_OPTIONS$1 = {
	freq: Frequency.YEARLY,
	dtstart: null,
	interval: 1,
	wkst: Days.MO,
	count: null,
	until: null,
	tzid: null,
	bysetpos: null,
	bymonth: null,
	bymonthday: null,
	bynmonthday: null,
	byyearday: null,
	byweekno: null,
	byweekday: null,
	bynweekday: null,
	byhour: null,
	byminute: null,
	bysecond: null,
	byeaster: null
};
var defaultKeys = Object.keys(DEFAULT_OPTIONS$1);
/**
*
* @param {Options?} options - see <http://labix.org/python-dateutil/#head-cf004ee9a75592797e076752b2a889c10f445418>
* - The only required option is `freq`, one of RRule.YEARLY, RRule.MONTHLY, ...
* @constructor
*/
var RRule$1 = function() {
	function RRule(options, noCache) {
		if (options === void 0) options = {};
		if (noCache === void 0) noCache = false;
		this._cache = noCache ? null : new Cache();
		this.origOptions = initializeOptions$1(options);
		var parsedOptions = parseOptions(options).parsedOptions;
		this.options = parsedOptions;
	}
	RRule.parseText = function(text, language) {
		return parseText(text, language);
	};
	RRule.fromText = function(text, language) {
		return fromText(text, language);
	};
	RRule.fromString = function(str) {
		return new RRule(RRule.parseString(str) || void 0);
	};
	RRule.prototype._iter = function(iterResult) {
		return iter(iterResult, this.options);
	};
	RRule.prototype._cacheGet = function(what, args) {
		if (!this._cache) return false;
		return this._cache._cacheGet(what, args);
	};
	RRule.prototype._cacheAdd = function(what, value, args) {
		if (!this._cache) return;
		return this._cache._cacheAdd(what, value, args);
	};
	/**
	* @param {Function} iterator - optional function that will be called
	* on each date that is added. It can return false
	* to stop the iteration.
	* @return Array containing all recurrences.
	*/
	RRule.prototype.all = function(iterator) {
		if (iterator) return this._iter(new CallbackIterResult("all", {}, iterator));
		var result = this._cacheGet("all");
		if (result === false) {
			result = this._iter(new IterResult("all", {}));
			this._cacheAdd("all", result);
		}
		return result;
	};
	/**
	* Returns all the occurrences of the rrule between after and before.
	* The inc keyword defines what happens if after and/or before are
	* themselves occurrences. With inc == True, they will be included in the
	* list, if they are found in the recurrence set.
	*
	* @return Array
	*/
	RRule.prototype.between = function(after, before, inc, iterator) {
		if (inc === void 0) inc = false;
		if (!isValidDate(after) || !isValidDate(before)) throw new Error("Invalid date passed in to RRule.between");
		var args = {
			before,
			after,
			inc
		};
		if (iterator) return this._iter(new CallbackIterResult("between", args, iterator));
		var result = this._cacheGet("between", args);
		if (result === false) {
			result = this._iter(new IterResult("between", args));
			this._cacheAdd("between", result, args);
		}
		return result;
	};
	/**
	* Returns the last recurrence before the given datetime instance.
	* The inc keyword defines what happens if dt is an occurrence.
	* With inc == True, if dt itself is an occurrence, it will be returned.
	*
	* @return Date or null
	*/
	RRule.prototype.before = function(dt, inc) {
		if (inc === void 0) inc = false;
		if (!isValidDate(dt)) throw new Error("Invalid date passed in to RRule.before");
		var args = {
			dt,
			inc
		};
		var result = this._cacheGet("before", args);
		if (result === false) {
			result = this._iter(new IterResult("before", args));
			this._cacheAdd("before", result, args);
		}
		return result;
	};
	/**
	* Returns the first recurrence after the given datetime instance.
	* The inc keyword defines what happens if dt is an occurrence.
	* With inc == True, if dt itself is an occurrence, it will be returned.
	*
	* @return Date or null
	*/
	RRule.prototype.after = function(dt, inc) {
		if (inc === void 0) inc = false;
		if (!isValidDate(dt)) throw new Error("Invalid date passed in to RRule.after");
		var args = {
			dt,
			inc
		};
		var result = this._cacheGet("after", args);
		if (result === false) {
			result = this._iter(new IterResult("after", args));
			this._cacheAdd("after", result, args);
		}
		return result;
	};
	/**
	* Returns the number of recurrences in this set. It will have go trough
	* the whole recurrence, if this hasn't been done before.
	*/
	RRule.prototype.count = function() {
		return this.all().length;
	};
	/**
	* Converts the rrule into its string representation
	*
	* @see <http://www.ietf.org/rfc/rfc2445.txt>
	* @return String
	*/
	RRule.prototype.toString = function() {
		return optionsToString(this.origOptions);
	};
	/**
	* Will convert all rules described in nlp:ToText
	* to text.
	*/
	RRule.prototype.toText = function(gettext, language, dateFormatter) {
		return toText(this, gettext, language, dateFormatter);
	};
	RRule.prototype.isFullyConvertibleToText = function() {
		return isFullyConvertible(this);
	};
	/**
	* @return a RRule instance with the same freq and options
	* as this one (cache is not cloned)
	*/
	RRule.prototype.clone = function() {
		return new RRule(this.origOptions);
	};
	RRule.FREQUENCIES = [
		"YEARLY",
		"MONTHLY",
		"WEEKLY",
		"DAILY",
		"HOURLY",
		"MINUTELY",
		"SECONDLY"
	];
	RRule.YEARLY = Frequency.YEARLY;
	RRule.MONTHLY = Frequency.MONTHLY;
	RRule.WEEKLY = Frequency.WEEKLY;
	RRule.DAILY = Frequency.DAILY;
	RRule.HOURLY = Frequency.HOURLY;
	RRule.MINUTELY = Frequency.MINUTELY;
	RRule.SECONDLY = Frequency.SECONDLY;
	RRule.MO = Days.MO;
	RRule.TU = Days.TU;
	RRule.WE = Days.WE;
	RRule.TH = Days.TH;
	RRule.FR = Days.FR;
	RRule.SA = Days.SA;
	RRule.SU = Days.SU;
	RRule.parseString = parseString;
	RRule.optionsToString = optionsToString;
	return RRule;
}();
// ../dsh-rust-port-checks/original-841f76d/node_modules/.pnpm/rrule@2.8.1/node_modules/rrule/dist/esm/iterset.js
function iterSet(iterResult, _rrule, _exrule, _rdate, _exdate, tzid) {
	var _exdateHash = {};
	var _accept = iterResult.accept;
	function evalExdate(after, before) {
		_exrule.forEach(function(rrule) {
			rrule.between(after, before, true).forEach(function(date) {
				_exdateHash[Number(date)] = true;
			});
		});
	}
	_exdate.forEach(function(date) {
		var zonedDate = new DateWithZone(date, tzid).rezonedDate();
		_exdateHash[Number(zonedDate)] = true;
	});
	iterResult.accept = function(date) {
		var dt = Number(date);
		if (isNaN(dt)) return _accept.call(this, date);
		if (!_exdateHash[dt]) {
			evalExdate(/* @__PURE__ */ new Date(dt - 1), new Date(dt + 1));
			if (!_exdateHash[dt]) {
				_exdateHash[dt] = true;
				return _accept.call(this, date);
			}
		}
		return true;
	};
	if (iterResult.method === "between") {
		evalExdate(iterResult.args.after, iterResult.args.before);
		iterResult.accept = function(date) {
			var dt = Number(date);
			if (!_exdateHash[dt]) {
				_exdateHash[dt] = true;
				return _accept.call(this, date);
			}
			return true;
		};
	}
	for (var i = 0; i < _rdate.length; i++) {
		var zonedDate = new DateWithZone(_rdate[i], tzid).rezonedDate();
		if (!iterResult.accept(new Date(zonedDate.getTime()))) break;
	}
	_rrule.forEach(function(rrule) {
		iter(iterResult, rrule.options);
	});
	var res = iterResult._result;
	sort(res);
	switch (iterResult.method) {
		case "all":
		case "between": return res;
		case "before": return res.length && res[res.length - 1] || null;
		default: return res.length && res[0] || null;
	}
}
// ../dsh-rust-port-checks/original-841f76d/node_modules/.pnpm/rrule@2.8.1/node_modules/rrule/dist/esm/rrulestr.js
/**
* RRuleStr
* To parse a set of rrule strings
*/
var DEFAULT_OPTIONS = {
	dtstart: null,
	cache: false,
	unfold: false,
	forceset: false,
	compatible: false,
	tzid: null
};
function parseInput(s, options) {
	var rrulevals = [];
	var rdatevals = [];
	var exrulevals = [];
	var exdatevals = [];
	var parsedDtstart = parseDtstart(s);
	var dtstart = parsedDtstart.dtstart;
	var tzid = parsedDtstart.tzid;
	splitIntoLines(s, options.unfold).forEach(function(line) {
		var _a;
		if (!line) return;
		var _b = breakDownLine(line), name = _b.name, parms = _b.parms, value = _b.value;
		switch (name.toUpperCase()) {
			case "RRULE":
				if (parms.length) throw new Error("unsupported RRULE parm: ".concat(parms.join(",")));
				rrulevals.push(parseString(line));
				break;
			case "RDATE":
				var rdateTzid = ((_a = /RDATE(?:;TZID=([^:=]+))?/i.exec(line)) !== null && _a !== void 0 ? _a : [])[1];
				if (rdateTzid && !tzid) tzid = rdateTzid;
				rdatevals = rdatevals.concat(parseRDate(value, parms));
				break;
			case "EXRULE":
				if (parms.length) throw new Error("unsupported EXRULE parm: ".concat(parms.join(",")));
				exrulevals.push(parseString(value));
				break;
			case "EXDATE":
				exdatevals = exdatevals.concat(parseRDate(value, parms));
				break;
			case "DTSTART": break;
			default: throw new Error("unsupported property: " + name);
		}
	});
	return {
		dtstart,
		tzid,
		rrulevals,
		rdatevals,
		exrulevals,
		exdatevals
	};
}
function buildRule(s, options) {
	var _a = parseInput(s, options), rrulevals = _a.rrulevals, rdatevals = _a.rdatevals, exrulevals = _a.exrulevals, exdatevals = _a.exdatevals, dtstart = _a.dtstart, tzid = _a.tzid;
	var noCache = options.cache === false;
	if (options.compatible) {
		options.forceset = true;
		options.unfold = true;
	}
	if (options.forceset || rrulevals.length > 1 || rdatevals.length || exrulevals.length || exdatevals.length) {
		var rset_1 = new RRuleSet(noCache);
		rset_1.dtstart(dtstart);
		rset_1.tzid(tzid || void 0);
		rrulevals.forEach(function(val) {
			rset_1.rrule(new RRule$1(groomRruleOptions(val, dtstart, tzid), noCache));
		});
		rdatevals.forEach(function(date) {
			rset_1.rdate(date);
		});
		exrulevals.forEach(function(val) {
			rset_1.exrule(new RRule$1(groomRruleOptions(val, dtstart, tzid), noCache));
		});
		exdatevals.forEach(function(date) {
			rset_1.exdate(date);
		});
		if (options.compatible && options.dtstart) rset_1.rdate(dtstart);
		return rset_1;
	}
	var val = rrulevals[0] || {};
	return new RRule$1(groomRruleOptions(val, val.dtstart || options.dtstart || dtstart, val.tzid || options.tzid || tzid), noCache);
}
function rrulestr(s, options) {
	if (options === void 0) options = {};
	return buildRule(s, initializeOptions(options));
}
function groomRruleOptions(val, dtstart, tzid) {
	return __assign(__assign({}, val), {
		dtstart,
		tzid
	});
}
function initializeOptions(options) {
	var invalid = [];
	var keys = Object.keys(options);
	var defaultKeys = Object.keys(DEFAULT_OPTIONS);
	keys.forEach(function(key) {
		if (!includes(defaultKeys, key)) invalid.push(key);
	});
	if (invalid.length) throw new Error("Invalid options: " + invalid.join(", "));
	return __assign(__assign({}, DEFAULT_OPTIONS), options);
}
function extractName(line) {
	if (line.indexOf(":") === -1) return {
		name: "RRULE",
		value: line
	};
	var _a = split(line, ":", 1);
	return {
		name: _a[0],
		value: _a[1]
	};
}
function breakDownLine(line) {
	var _a = extractName(line), name = _a.name, value = _a.value;
	var parms = name.split(";");
	if (!parms) throw new Error("empty property name");
	return {
		name: parms[0].toUpperCase(),
		parms: parms.slice(1),
		value
	};
}
function splitIntoLines(s, unfold) {
	if (unfold === void 0) unfold = false;
	s = s && s.trim();
	if (!s) throw new Error("Invalid empty string");
	if (!unfold) return s.split(/\s/);
	var lines = s.split("\n");
	var i = 0;
	while (i < lines.length) {
		var line = lines[i] = lines[i].replace(/\s+$/g, "");
		if (!line) lines.splice(i, 1);
		else if (i > 0 && line[0] === " ") {
			lines[i - 1] += line.slice(1);
			lines.splice(i, 1);
		} else i += 1;
	}
	return lines;
}
function validateDateParm(parms) {
	parms.forEach(function(parm) {
		if (!/(VALUE=DATE(-TIME)?)|(TZID=)/.test(parm)) throw new Error("unsupported RDATE/EXDATE parm: " + parm);
	});
}
function parseRDate(rdateval, parms) {
	validateDateParm(parms);
	return rdateval.split(",").map(function(datestr) {
		return untilStringToDate(datestr);
	});
}
// ../dsh-rust-port-checks/original-841f76d/node_modules/.pnpm/rrule@2.8.1/node_modules/rrule/dist/esm/rruleset.js
function createGetterSetter(fieldName) {
	var _this = this;
	return function(field) {
		if (field !== void 0) _this["_".concat(fieldName)] = field;
		if (_this["_".concat(fieldName)] !== void 0) return _this["_".concat(fieldName)];
		for (var i = 0; i < _this._rrule.length; i++) {
			var field_1 = _this._rrule[i].origOptions[fieldName];
			if (field_1) return field_1;
		}
	};
}
var RRuleSet = function(_super) {
	__extends(RRuleSet, _super);
	/**
	*
	* @param {Boolean?} noCache
	* The same stratagy as RRule on cache, default to false
	* @constructor
	*/
	function RRuleSet(noCache) {
		if (noCache === void 0) noCache = false;
		var _this = _super.call(this, {}, noCache) || this;
		_this.dtstart = createGetterSetter.apply(_this, ["dtstart"]);
		_this.tzid = createGetterSetter.apply(_this, ["tzid"]);
		_this._rrule = [];
		_this._rdate = [];
		_this._exrule = [];
		_this._exdate = [];
		return _this;
	}
	RRuleSet.prototype._iter = function(iterResult) {
		return iterSet(iterResult, this._rrule, this._exrule, this._rdate, this._exdate, this.tzid());
	};
	/**
	* Adds an RRule to the set
	*
	* @param {RRule}
	*/
	RRuleSet.prototype.rrule = function(rrule) {
		_addRule(rrule, this._rrule);
	};
	/**
	* Adds an EXRULE to the set
	*
	* @param {RRule}
	*/
	RRuleSet.prototype.exrule = function(rrule) {
		_addRule(rrule, this._exrule);
	};
	/**
	* Adds an RDate to the set
	*
	* @param {Date}
	*/
	RRuleSet.prototype.rdate = function(date) {
		_addDate(date, this._rdate);
	};
	/**
	* Adds an EXDATE to the set
	*
	* @param {Date}
	*/
	RRuleSet.prototype.exdate = function(date) {
		_addDate(date, this._exdate);
	};
	/**
	* Get list of included rrules in this recurrence set.
	*
	* @return List of rrules
	*/
	RRuleSet.prototype.rrules = function() {
		return this._rrule.map(function(e) {
			return rrulestr(e.toString());
		});
	};
	/**
	* Get list of excluded rrules in this recurrence set.
	*
	* @return List of exrules
	*/
	RRuleSet.prototype.exrules = function() {
		return this._exrule.map(function(e) {
			return rrulestr(e.toString());
		});
	};
	/**
	* Get list of included datetimes in this recurrence set.
	*
	* @return List of rdates
	*/
	RRuleSet.prototype.rdates = function() {
		return this._rdate.map(function(e) {
			return new Date(e.getTime());
		});
	};
	/**
	* Get list of included datetimes in this recurrence set.
	*
	* @return List of exdates
	*/
	RRuleSet.prototype.exdates = function() {
		return this._exdate.map(function(e) {
			return new Date(e.getTime());
		});
	};
	RRuleSet.prototype.valueOf = function() {
		var result = [];
		if (!this._rrule.length && this._dtstart) result = result.concat(optionsToString({ dtstart: this._dtstart }));
		this._rrule.forEach(function(rrule) {
			result = result.concat(rrule.toString().split("\n"));
		});
		this._exrule.forEach(function(exrule) {
			result = result.concat(exrule.toString().split("\n").map(function(line) {
				return line.replace(/^RRULE:/, "EXRULE:");
			}).filter(function(line) {
				return !/^DTSTART/.test(line);
			}));
		});
		if (this._rdate.length) result.push(rdatesToString("RDATE", this._rdate, this.tzid()));
		if (this._exdate.length) result.push(rdatesToString("EXDATE", this._exdate, this.tzid()));
		return result;
	};
	/**
	* to generate recurrence field such as:
	* DTSTART:19970902T010000Z
	* RRULE:FREQ=YEARLY;COUNT=2;BYDAY=TU
	* RRULE:FREQ=YEARLY;COUNT=1;BYDAY=TH
	*/
	RRuleSet.prototype.toString = function() {
		return this.valueOf().join("\n");
	};
	/**
	* Create a new RRuleSet Object completely base on current instance
	*/
	RRuleSet.prototype.clone = function() {
		var rrs = new RRuleSet(!!this._cache);
		this._rrule.forEach(function(rule) {
			return rrs.rrule(rule.clone());
		});
		this._exrule.forEach(function(rule) {
			return rrs.exrule(rule.clone());
		});
		this._rdate.forEach(function(date) {
			return rrs.rdate(new Date(date.getTime()));
		});
		this._exdate.forEach(function(date) {
			return rrs.exdate(new Date(date.getTime()));
		});
		return rrs;
	};
	return RRuleSet;
}(RRule$1);
function _addRule(rrule, collection) {
	if (!(rrule instanceof RRule$1)) throw new TypeError(String(rrule) + " is not RRule instance");
	if (!includes(collection.map(String), String(rrule))) collection.push(rrule);
}
function _addDate(date, collection) {
	if (!(date instanceof Date)) throw new TypeError(String(date) + " is not Date instance");
	if (!includes(collection.map(Number), Number(date))) {
		collection.push(date);
		sort(collection);
	}
}
function rdatesToString(param, rdates, tzid) {
	var isUTC = !tzid || tzid.toUpperCase() === "UTC";
	var header = isUTC ? "".concat(param, ":") : "".concat(param, ";TZID=").concat(tzid, ":");
	var dateString = rdates.map(function(rdate) {
		return timeToUntilString(rdate.valueOf(), isUTC);
	}).join(",");
	return "".concat(header).concat(dateString);
}
// ../dsh-rust-port-checks/ui1-tmp/build-check/util-time/rrule.js
/** Bounded RFC 5545 recurrence over UTC or explicit local wall time. */
/** Require a canonical zone while retaining the parser's validation result. */
function validatedZone(value) {
	const result = canonicalizeTimeZone(value);
	if (result.kind === "rejected") throw new RecurrenceInputError("time_zone", "TZID must be UTC or a valid IANA Area/Location name.", { cause: result });
	return result.timeZone;
}
/** Largest accepted COUNT; a longer finite recurrence uses UNTIL. */
var MAX_RRULE_COUNT = 1e3;
/** Largest number of occurrences that one FREQ period may generate: every minute of one week. */
var MAX_PERIOD_CANDIDATES = 10080;
/** Largest number of BYSETPOS values. */
var MAX_SET_POSITIONS = 31;
/** Earliest DTSTART and UNTIL year; the recurrence library reads years 0000 through 0099 as 1900 through 1999. */
var MIN_RRULE_YEAR = 100;
var DAY_MS = 864e5;
/** Latest wall time that the recurrence library can generate or read as a DTSTART. */
var LAST_RRULE_WALL_MS = Date.UTC(9999, 11, 31, 23, 59, 59);
/** FREQ periods in one 400-year Gregorian cycle; after a cycle, weekdays and leap days repeat. */
var CYCLE_PERIODS = {
	MINUTELY: 0xc8a23a0,
	HOURLY: 3506328,
	DAILY: 146097,
	WEEKLY: 20871,
	MONTHLY: 4800,
	YEARLY: 400
};
/** Length of one 400-year Gregorian cycle in milliseconds. */
var CYCLE_MS = CYCLE_PERIODS.DAILY * DAY_MS;
/** RFC 5545 weekday codes; index 0 is Monday, as in the recurrence library. */
var WEEKDAYS = [
	"MO",
	"TU",
	"WE",
	"TH",
	"FR",
	"SA",
	"SU"
];
var SUPPORTED_PARTS = [
	"FREQ",
	"INTERVAL",
	"COUNT",
	"UNTIL",
	"WKST",
	"BYSECOND",
	"BYMINUTE",
	"BYHOUR",
	"BYDAY",
	"BYMONTHDAY",
	"BYYEARDAY",
	"BYWEEKNO",
	"BYMONTH",
	"BYSETPOS"
];
var LIST_RANGES = /* @__PURE__ */ new Map([
	["BYSECOND", {
		min: 0,
		max: 59
	}],
	["BYMINUTE", {
		min: 0,
		max: 59
	}],
	["BYHOUR", {
		min: 0,
		max: 23
	}],
	["BYMONTHDAY", {
		min: -31,
		max: 31
	}],
	["BYYEARDAY", {
		min: -366,
		max: 366
	}],
	["BYWEEKNO", {
		min: -53,
		max: 53
	}],
	["BYMONTH", {
		min: 1,
		max: 12
	}],
	["BYSETPOS", {
		min: -366,
		max: 366
	}]
]);
/** BY lists whose values the recurrence library combines into the times of one day. */
var TIME_PARTS = [
	"BYHOUR",
	"BYMINUTE",
	"BYSECOND"
];
var DTSTART_UTC = /^DTSTART:\d{8}T\d{6}Z$/;
var DTSTART_ZONED = /^DTSTART;TZID=[^:;]+:\d{8}T\d{6}$/;
var BASIC_UTC = /^\d{8}T\d{6}Z$/;
var UNSIGNED_INTEGER = /^\d+$/;
var SIGNED_INTEGER = /^[+-]?\d+$/;
var WEEKDAY_SELECTOR = /^(?:[+-]?(?:[1-9]|[1-4]\d|5[0-3]))?(?:MO|TU|WE|TH|FR|SA|SU)$/;
/** Read a matched basic date-time `YYYYMMDDTHHMMSS` as UTC-shaped epoch milliseconds, rejecting normalization. */
function basicTime(field, text) {
	const year = Number(text.slice(0, 4));
	const month = Number(text.slice(4, 6));
	const day = Number(text.slice(6, 8));
	const hour = Number(text.slice(9, 11));
	const minute = Number(text.slice(11, 13));
	const second = Number(text.slice(13, 15));
	const message = `${field} must be a real calendar date and time in years 0100 through 9999.`;
	if (year < MIN_RRULE_YEAR) throw new RecurrenceInputError("syntax", message);
	try {
		import_index_umd.Temporal.PlainDateTime.from({
			year,
			month,
			day,
			hour,
			minute,
			second
		}, { overflow: "reject" });
	} catch (error) {
		throw new RecurrenceInputError("syntax", message, { cause: error });
	}
	return Date.UTC(year, month - 1, day, hour, minute, second);
}
/** Split the input into its trimmed DTSTART and RRULE lines. */
function recurrenceLines(value) {
	const [startLine, ruleLine, ...rest] = value.replaceAll("\r\n", "\n").trim().split("\n").map((line) => line.trim()).filter(Boolean);
	if (startLine === void 0 || ruleLine === void 0 || rest.length > 0 || !startLine.startsWith("DTSTART") || !ruleLine.startsWith("RRULE:")) throw new RecurrenceInputError("syntax", "rrule must contain one DTSTART line followed by one RRULE line.");
	return [startLine, ruleLine];
}
/** Read DTSTART as its canonical zone and UTC-shaped wall time. */
function parseStart(line) {
	if (DTSTART_UTC.test(line)) return {
		timeZone: "UTC",
		start: basicTime("DTSTART", line.slice(-16, -1))
	};
	if (!DTSTART_ZONED.test(line)) throw new RecurrenceInputError("syntax", "DTSTART must use UTC with Z or a local date-time with an explicit TZID.");
	return {
		timeZone: validatedZone(line.slice(13, -16)),
		start: basicTime("DTSTART", line.slice(-15))
	};
}
/** Split the RRULE line into its parts in input order. */
function ruleParts(line) {
	const parts = /* @__PURE__ */ new Map();
	for (const component of line.slice(6).split(";")) {
		const separator = component.indexOf("=");
		const key = component.slice(0, separator);
		const text = component.slice(separator + 1);
		if (separator <= 0 || text.length === 0 || parts.has(key)) throw new RecurrenceInputError("syntax", "RRULE fields must be non-empty and unique.");
		if (!SUPPORTED_PARTS.includes(key)) throw new RecurrenceInputError("syntax", `RRULE supports only ${SUPPORTED_PARTS.join(", ")}.`);
		parts.set(key, text);
	}
	return parts;
}
/** Recognize a FREQ value that this module enumerates. */
function isFrequency(value) {
	return Object.hasOwn(CYCLE_PERIODS, value);
}
/** Read FREQ; SECONDLY is valid RFC 5545 but violates the 60-second occurrence spacing. */
function frequencyOf(text) {
	if (text === void 0) throw new RecurrenceInputError("syntax", "RRULE must contain FREQ.");
	if (text === "SECONDLY") throw new RecurrenceInputError("density", "FREQ=SECONDLY is not supported; occurrences must be at least 60 seconds apart.");
	if (!isFrequency(text)) throw new RecurrenceInputError("syntax", "FREQ must be MINUTELY, HOURLY, DAILY, WEEKLY, MONTHLY, or YEARLY.");
	return text;
}
/** Read an optional unsigned part from 1 through max. */
function positiveValue(text, max, message) {
	if (text === void 0) return void 0;
	const value = Number(text);
	if (!UNSIGNED_INTEGER.test(text) || value < 1 || value > max) throw new RecurrenceInputError("syntax", message);
	return value;
}
/** Read an optional UNTIL as an actual UTC instant. */
function untilOf(text) {
	if (text === void 0) return void 0;
	if (!BASIC_UTC.test(text)) throw new RecurrenceInputError("syntax", "UNTIL must be an absolute UTC date-time ending in Z.");
	return basicTime("UNTIL", text.slice(0, -1));
}
/** Read WKST as a weekday index; RFC 5545 defaults it to Monday. */
function weekStartOf(text) {
	const index = WEEKDAYS.indexOf(text ?? "MO");
	if (index < 0) throw new RecurrenceInputError("syntax", "WKST must be MO, TU, WE, TH, FR, SA, or SU.");
	return index;
}
/** Read one numeric BY list whose values are unique and in range. */
function listValues(key, text, range) {
	const signed = range.min < 0;
	const values = text.split(",").map((item) => {
		const value = Number(item);
		if (!(signed ? SIGNED_INTEGER : UNSIGNED_INTEGER).test(item) || value < range.min || value > range.max || signed && value === 0) throw new RecurrenceInputError("syntax", `${key} values must be integers from ${range.min} to ${range.max}${signed ? ", excluding 0" : ""}.`);
		return value;
	});
	if (new Set(values).size !== values.length) throw new RecurrenceInputError("syntax", `${key} values must be unique.`);
	return values;
}
/** Read an optional BYDAY list; `+2TU` and `2TU` select the same day. */
function byDayOf(text) {
	if (text === void 0) return void 0;
	const selectors = text.split(",");
	const seen = /* @__PURE__ */ new Set();
	let ordinals = 0;
	for (const selector of selectors) {
		if (!WEEKDAY_SELECTOR.test(selector)) throw new RecurrenceInputError("syntax", "BYDAY contains an invalid weekday selector.");
		const ordinal = selector.slice(0, -2);
		seen.add(`${Number(ordinal)}${selector.slice(-2)}`);
		if (ordinal.length > 0) ordinals += 1;
	}
	if (seen.size !== selectors.length) throw new RecurrenceInputError("syntax", "BYDAY values must be unique.");
	return {
		entries: selectors.length,
		ordinals
	};
}
/** Decode every RRULE part value. */
function ruleValues(parts) {
	const frequency = frequencyOf(parts.get("FREQ"));
	const interval = positiveValue(parts.get("INTERVAL"), Number.MAX_SAFE_INTEGER, "INTERVAL must be a positive safe integer.");
	const count = positiveValue(parts.get("COUNT"), MAX_RRULE_COUNT, `COUNT must be an integer from 1 to ${MAX_RRULE_COUNT}; use UNTIL for a longer finite recurrence.`);
	const until = untilOf(parts.get("UNTIL"));
	const weekStart = weekStartOf(parts.get("WKST"));
	const lists = /* @__PURE__ */ new Map();
	for (const [key, range] of LIST_RANGES) {
		const text = parts.get(key);
		if (text !== void 0) lists.set(key, listValues(key, text, range));
	}
	return {
		frequency,
		interval: interval ?? 1,
		count,
		until,
		weekStart,
		lists,
		byDay: byDayOf(parts.get("BYDAY"))
	};
}
/** Reject a part combination that RFC 5545 forbids or that breaks the 60-second occurrence spacing. */
function checkCombination(values) {
	const { frequency, lists, byDay } = values;
	const ordinals = byDay?.ordinals ?? 0;
	if (values.count !== void 0 && values.until !== void 0) throw new RecurrenceInputError("syntax", "RRULE must not contain both COUNT and UNTIL.");
	if ((lists.get("BYSECOND")?.length ?? 1) > 1) throw new RecurrenceInputError("density", "BYSECOND must contain one value; occurrences must be at least 60 seconds apart.");
	if ((frequency === "MINUTELY" || frequency === "HOURLY") && (lists.size > 0 || byDay !== void 0)) throw new RecurrenceInputError("syntax", `FREQ=${frequency} does not support BY rule parts; use FREQ=DAILY or FREQ=WEEKLY with BYHOUR and BYMINUTE.`);
	for (const key of ["BYWEEKNO", "BYYEARDAY"]) if (lists.has(key) && frequency !== "YEARLY") throw new RecurrenceInputError("syntax", `${key} requires FREQ=YEARLY.`);
	if (lists.has("BYMONTHDAY") && frequency !== "MONTHLY" && frequency !== "YEARLY") throw new RecurrenceInputError("syntax", "BYMONTHDAY requires FREQ=MONTHLY or FREQ=YEARLY.");
	if (ordinals > 0 && frequency !== "MONTHLY" && frequency !== "YEARLY") throw new RecurrenceInputError("syntax", "BYDAY ordinals require FREQ=MONTHLY or FREQ=YEARLY.");
	if (ordinals > 0 && lists.has("BYWEEKNO")) throw new RecurrenceInputError("syntax", "BYDAY ordinals cannot be combined with BYWEEKNO.");
	if (lists.has("BYSETPOS") && lists.size === 1 && byDay === void 0) throw new RecurrenceInputError("syntax", "BYSETPOS requires another BY rule part.");
}
/** Return an upper bound on BYDAY days in one month or year, or Infinity without BYDAY. */
function byDayDays(byDay, perWeekday) {
	return byDay === void 0 ? 1e400 : byDay.ordinals + perWeekday * (byDay.entries - byDay.ordinals);
}
/**
* Return an upper bound on the days that one FREQ period selects; the rule carries its DTSTART defaults explicitly.
*
* One BYWEEKNO value selects at most 9 days of a year, because the year can also contain days of the adjacent year's
* week with that number.
*/
function periodDays(values) {
	const { lists, byDay } = values;
	const size = (key) => lists.get(key)?.length ?? 1e400;
	const months = lists.get("BYMONTH")?.length;
	switch (values.frequency) {
		case "MINUTELY":
		case "HOURLY":
		case "DAILY": return 1;
		case "WEEKLY": return Math.min(7, byDayDays(byDay, 1));
		case "MONTHLY": return Math.min(31, size("BYMONTHDAY"), byDayDays(byDay, 5));
		case "YEARLY":
			if (months === void 0) return Math.min(366, size("BYYEARDAY"), 12 * size("BYMONTHDAY"), 9 * size("BYWEEKNO"), byDayDays(byDay, 53));
			return Math.min(31 * months, size("BYYEARDAY"), months * size("BYMONTHDAY"), 9 * size("BYWEEKNO"), months * byDayDays(byDay, 5));
	}
}
/**
* Reject a rule whose FREQ period can generate more occurrences than one enumeration may visit.
* @param values - Rule values with the DTSTART defaults explicit.
*/
function checkCost(values, rejectIneffectiveSetPositions) {
	const times = [
		"BYHOUR",
		"BYMINUTE",
		"BYSECOND"
	].reduce((product, key) => product * (values.lists.get(key)?.length ?? 1), 1);
	const candidates = periodDays(values) * times;
	if (candidates > MAX_PERIOD_CANDIDATES) throw new RecurrenceInputError("density", `One FREQ period of this RRULE can contain up to ${candidates} occurrences; the limit is ${MAX_PERIOD_CANDIDATES}.`);
	const positions = values.lists.get("BYSETPOS") ?? [];
	if (rejectIneffectiveSetPositions && candidates === 1 && positions.length > 0) throw new RecurrenceInputError("syntax", `BYSETPOS has no effect because one FREQ=${values.frequency} period of this RRULE contains at most 1 occurrence. BYSETPOS selects among the occurrences of one period; for example, FREQ=MONTHLY;BYDAY=MO,TU,WE,TH,FR;BYSETPOS=-1 selects the last weekday of each month.`);
	if (positions.length > MAX_SET_POSITIONS) throw new RecurrenceInputError("syntax", `BYSETPOS must contain at most ${MAX_SET_POSITIONS} values.`);
	if (positions.some((position) => Math.abs(position) > candidates)) throw new RecurrenceInputError("syntax", `BYSETPOS values must be from 1 to ${candidates} or from -${candidates} to -1; one FREQ period of this RRULE contains at most ${candidates} occurrences.`);
}
/** Return the parts that the recurrence library derives from DTSTART when a DAILY or longer rule omits them. */
function startDefaults(values, start) {
	const defaults = /* @__PURE__ */ new Map();
	const { frequency, lists, byDay } = values;
	if (frequency === "MINUTELY" || frequency === "HOURLY") return defaults;
	const date = new Date(start);
	if (!lists.has("BYHOUR")) defaults.set("BYHOUR", String(date.getUTCHours()));
	if (!lists.has("BYMINUTE")) defaults.set("BYMINUTE", String(date.getUTCMinutes()));
	if (!lists.has("BYSECOND")) defaults.set("BYSECOND", String(date.getUTCSeconds()));
	if (byDay !== void 0 || lists.has("BYMONTHDAY") || lists.has("BYYEARDAY") || lists.has("BYWEEKNO")) return defaults;
	if (frequency === "WEEKLY") defaults.set("BYDAY", new Weekday((date.getUTCDay() + 6) % 7).toString());
	if (frequency === "MONTHLY" || frequency === "YEARLY") defaults.set("BYMONTHDAY", String(date.getUTCDate()));
	if (frequency === "YEARLY" && !lists.has("BYMONTH")) defaults.set("BYMONTH", String(date.getUTCMonth() + 1));
	return defaults;
}
/** Return the greatest common divisor of two positive safe integers. */
function gcd(left, right) {
	return right === 0 ? left : gcd(right, left % right);
}
/**
* Validate a rule completely, then derive its enumeration inputs.
* @param value - DTSTART and RRULE content.
*/
function prepareRRule(value, rejectIneffectiveSetPositions) {
	const [startLine, ruleLine] = recurrenceLines(value);
	const { timeZone, start } = parseStart(startLine);
	if (instantOf(new Date(start), timeZone) === void 0) throw new RecurrenceInputError("syntax", "DTSTART must be a real local date and time in its time zone.");
	const parts = ruleParts(ruleLine);
	const values = ruleValues(parts);
	checkCombination(values);
	const recurrenceParts = new Map([...parts, ...startDefaults(values, start)]);
	const recurrenceValues = ruleValues(recurrenceParts);
	checkCost(recurrenceValues, rejectIneffectiveSetPositions);
	recurrenceParts.delete("COUNT");
	recurrenceParts.delete("UNTIL");
	for (const key of TIME_PARTS) {
		const list = recurrenceValues.lists.get(key);
		if (list !== void 0) recurrenceParts.set(key, list.toSorted((left, right) => left - right).join(","));
	}
	const recurrence = [...recurrenceParts].map(([key, text]) => `${key}=${text}`).join(";");
	return {
		normalized: `${startLine}\n${ruleLine}`,
		timeZone,
		start,
		frequency: values.frequency,
		interval: values.interval,
		weekStart: values.weekStart,
		count: values.count,
		limit: values.until ?? MAX_FOUR_DIGIT_YEAR_MS,
		recurrence: `RRULE:${recurrence}`,
		invalidRunLimit: CYCLE_MS * values.interval / gcd(values.interval, CYCLE_PERIODS[values.frequency])
	};
}
/** Express an actual instant as UTC-shaped wall time in a zone. */
function wallOf(epoch, timeZone) {
	return epoch + import_index_umd.Temporal.Instant.fromEpochMilliseconds(epoch).toZonedDateTimeISO(timeZone).offsetNanoseconds / 1e6;
}
/** Resolve a UTC-shaped wall time to its earlier actual instant, or undefined inside a forward transition. */
function instantOf(date, timeZone) {
	return resolveLocalInstant(new import_index_umd.Temporal.PlainDateTime(date.getUTCFullYear(), date.getUTCMonth() + 1, date.getUTCDate(), date.getUTCHours(), date.getUTCMinutes(), date.getUTCSeconds()), timeZone);
}
/** Format UTC-shaped epoch milliseconds as a basic date-time without its Z. */
function basic(epoch) {
	return new Date(epoch).toISOString().replaceAll("-", "").replaceAll(":", "").slice(0, 15);
}
/** Return the epoch day of UTC-shaped epoch milliseconds. */
function dayOf(epoch) {
	return Math.floor(epoch / DAY_MS);
}
/** Return the epoch day of the week start at or before an epoch day; epoch day 0 is a Thursday. */
function weekStartDay(day, weekStart) {
	return day - ((day + 3 - weekStart) % 7 + 7) % 7;
}
/** Return the absolute month number of UTC-shaped epoch milliseconds. */
function monthOf(epoch) {
	const date = new Date(epoch);
	return date.getUTCFullYear() * 12 + date.getUTCMonth();
}
/** Return the year of UTC-shaped epoch milliseconds. */
function yearOf(epoch) {
	return new Date(epoch).getUTCFullYear();
}
/** Return the latest point `origin + k * step` at or before value. */
function floorStep(origin, value, step) {
	return origin + Math.floor((value - origin) / step) * step;
}
/** Return the start of the INTERVAL-aligned FREQ period that contains a wall time at or after DTSTART. */
function periodStart(prepared, wall) {
	const { start, interval, weekStart } = prepared;
	switch (prepared.frequency) {
		case "MINUTELY": return floorStep(start, wall, interval * 6e4);
		case "HOURLY": return floorStep(start, wall, interval * 36e5);
		case "DAILY": return floorStep(dayOf(start), dayOf(wall), interval) * DAY_MS;
		case "WEEKLY": return floorStep(weekStartDay(dayOf(start), weekStart), weekStartDay(dayOf(wall), weekStart), 7 * interval) * DAY_MS;
		case "MONTHLY": {
			const month = floorStep(monthOf(start), monthOf(wall), interval);
			return Date.UTC(Math.floor(month / 12), month % 12, 1);
		}
		case "YEARLY": return Date.UTC(floorStep(yearOf(start), yearOf(wall), interval), 0, 1);
	}
}
/**
* Return the enumeration start for the period that contains a wall time.
*
* The first period keeps the original DTSTART, because the library truncates a first WEEKLY period at DTSTART.
*/
function periodAnchor(prepared, wall) {
	return wall > prepared.start ? Math.max(periodStart(prepared, wall), prepared.start) : prepared.start;
}
/** Build the library rule that enumerates UTC-shaped wall times from a period start. */
function libraryRule(prepared, anchor) {
	return rrulestr(`DTSTART:${basic(anchor)}Z\n${prepared.recurrence}`);
}
/**
* Report whether the rule can generate a wall time.
*
* Whole 400-year cycles preserve the Gregorian calendar, so the scan starts at the latest equivalent period that leaves one
* complete calendar and INTERVAL cycle before year 9999. A rule without a wall time therefore costs at most two cycles.
*/
function hasCandidate(prepared) {
	if (prepared.frequency === "MINUTELY" || prepared.frequency === "HOURLY") return true;
	const first = periodStart(prepared, prepared.start);
	const firstYear = yearOf(first);
	const years = CYCLE_PERIODS.YEARLY;
	const cycleYears = years * prepared.interval / gcd(prepared.interval, CYCLE_PERIODS[prepared.frequency]);
	const anchor = first + Math.max(firstYear < MIN_RRULE_YEAR ? 1 : 0, Math.floor((9999 - firstYear - cycleYears - 1) / years)) * CYCLE_MS;
	return libraryRule(prepared, anchor).after(new Date(anchor), true) !== null;
}
/**
* Find the latest occurrence at or before a decision among wall times from one start, and the first later occurrence.
*
* Wall times at or before the decision wall time convert to instants only from the latest one backwards.
*/
function scanWindow(prepared, fromWall, decision) {
	const window = {
		latest: void 0,
		next: void 0
	};
	if (fromWall > LAST_RRULE_WALL_MS) return window;
	const bound = Math.min(decision, prepared.limit);
	const boundWall = wallOf(bound, prepared.timeZone);
	const below = [];
	const run = { lastValidWall: boundWall };
	libraryRule(prepared, periodAnchor(prepared, fromWall)).all((date) => {
		const wall = date.getTime();
		if (wall < fromWall) return true;
		if (wall <= boundWall) {
			below.push(date);
			return true;
		}
		if (wall >= prepared.limit + DAY_MS) return false;
		const instant = instantOf(date, prepared.timeZone);
		if (instant === void 0) return wall - run.lastValidWall <= prepared.invalidRunLimit;
		run.lastValidWall = wall;
		if (instant <= bound) {
			window.latest = instant;
			return true;
		}
		if (instant <= prepared.limit) window.next = instant;
		return false;
	});
	while (window.latest === void 0) {
		const date = below.pop();
		if (date === void 0) break;
		const instant = instantOf(date, prepared.timeZone);
		if (instant !== void 0 && instant <= bound) window.latest = instant;
	}
	return window;
}
/** Find the latest due occurrence; the window starts two days before the decision and doubles while it has none. */
function dispatchWindow(prepared, saved, decision) {
	const savedWall = wallOf(saved, prepared.timeZone);
	const boundWall = wallOf(Math.min(decision, prepared.limit), prepared.timeZone);
	for (let span = 2 * DAY_MS;; span *= 2) {
		const fromWall = Math.max(boundWall - span, savedWall);
		const window = scanWindow(prepared, fromWall, decision);
		if (window.latest !== void 0 || fromWall === savedWall) return window;
	}
}
/** Enumerate distinct COUNT instances from DTSTART through the first occurrence after a decision. */
function countWindow(prepared, decision, count) {
	const window = {
		latest: void 0,
		next: void 0
	};
	const run = {
		remaining: count,
		lastValidWall: prepared.start
	};
	libraryRule(prepared, prepared.start).all((date) => {
		const wall = date.getTime();
		const instant = instantOf(date, prepared.timeZone);
		if (instant === void 0) return wall - run.lastValidWall <= prepared.invalidRunLimit;
		if (instant === window.latest) return true;
		run.lastValidWall = wall;
		if (instant > decision) {
			if (instant <= MAX_FOUR_DIGIT_YEAR_MS) window.next = instant;
			return false;
		}
		window.latest = instant;
		run.remaining -= 1;
		return run.remaining > 0;
	});
	return window;
}
/** Format the first occurrence strictly after a representable reference time. */
function nextOccurrence(prepared, after) {
	if (!hasCandidate(prepared)) return void 0;
	const next = prepared.count === void 0 ? scanWindow(prepared, wallOf(after, prepared.timeZone), after).next : countWindow(prepared, after, prepared.count).next;
	return next === void 0 ? void 0 : new Date(next).toISOString();
}
/** Parsed two-line DTSTART/RRULE value with bounded occurrence arithmetic. */
var RRule = class RRule {
	prepared;
	constructor(prepared) {
		this.prepared = prepared;
	}
	/** Trimmed two-line expression; DTSTART owns the zone and recurrence anchor. */
	get expression() {
		return this.prepared.normalized;
	}
	/** Canonical zone from DTSTART, or UTC for a Z start. */
	get timeZone() {
		return this.prepared.timeZone;
	}
	/**
	* Validate syntax and enumeration cost before any occurrence search.
	* @param expression - Exactly one DTSTART line followed by one RRULE line.
	* @param options - Optional stricter BYSETPOS authoring checks.
	* @returns A bounded parsed value, or a syntax, zone, or density refusal.
	*/
	static parse(expression, options = {}) {
		return parseRecurrence(() => {
			const rule = new RRule(prepareRRule(expression, options.rejectIneffectiveSetPositions ?? false));
			Object.freeze(rule);
			return rule;
		});
	}
	/**
	* First occurrence strictly after the explicit lower bound, or exhaustion.
	* @param after - Representable epoch milliseconds that the occurrence must exceed.
	* @returns The UTC occurrence, or exhaustion of the accepted rule.
	*/
	next(after) {
		if (!isFourDigitYearInstant(after)) throw new RangeError("RRULE lower bound must be a four-digit-year instant");
		return nextOccurrence(this.prepared, after);
	}
	/**
	* Latest due occurrence and first future occurrence, retaining the committed floor.
	* @param scheduledAt - Canonical four-digit-year UTC occurrence with milliseconds, retained across zone-data changes.
	* @param acceptedAt - Representable decision time at or after that occurrence.
	* @returns The latest due occurrence and optional future successor.
	* @throws RangeError when either instant is invalid or the decision precedes the committed occurrence.
	*/
	resolve(scheduledAt, acceptedAt) {
		const savedTarget = recurrenceDecision(scheduledAt, acceptedAt);
		const prepared = this.prepared;
		const window = prepared.count === void 0 ? dispatchWindow(prepared, savedTarget, acceptedAt) : countWindow(prepared, acceptedAt, prepared.count);
		const occurrenceAt = new Date(Math.max(window.latest ?? savedTarget, savedTarget)).toISOString();
		const nextScheduledAt = window.next === void 0 ? void 0 : new Date(window.next).toISOString();
		return Object.freeze(nextScheduledAt === void 0 ? { occurrenceAt } : {
			occurrenceAt,
			nextScheduledAt
		});
	}
};
// ../dsh-rust-port-checks/ui1-tmp/build-check/util-time/index.js
/**
* Time vocabulary shared by the boundaries that accept a caller's zone or a
* wall-clock selector, elapsed span, or bounded Cron/RRULE recurrence.
*
* The library validates, canonicalizes, parses, and renders one canonical instant
* format; it produces no model-facing text and owns no failure vocabulary. A refusal that carries a
* reason is a discriminated result, and each caller maps that reason onto its
* own domain code and diagnostic. `canonicalClientTimeZone` is the wire-boundary
* form and answers a name or `undefined`; `formatFourDigitYearInstant` and
* `resolveLocalInstant` take already-validated values and answer a string or
* epoch milliseconds directly; `Duration` holds a span in milliseconds with no
* implicit numeric conversion. Cron and RRule parse distinct recurrence types
* and compute occurrences from explicit times without task state or timers.
* @module @deepseek-ai/dsh-util-time
*/
var util_time_exports = /* @__PURE__ */ __exportAll({
	CRON_SEARCH_HORIZON_YEARS: () => 400,
	Cron: () => Cron,
	Duration: () => Duration,
	MAX_FOUR_DIGIT_YEAR_MS: () => MAX_FOUR_DIGIT_YEAR_MS,
	MIN_FOUR_DIGIT_YEAR_MS: () => MIN_FOUR_DIGIT_YEAR_MS,
	RRule: () => RRule,
	canonicalClientTimeZone: () => canonicalClientTimeZone,
	canonicalizeTimeZone: () => canonicalizeTimeZone,
	formatFourDigitYearInstant: () => formatFourDigitYearInstant,
	fourDigitYearEpoch: () => fourDigitYearEpoch,
	isFourDigitYearInstant: () => isFourDigitYearInstant,
	parseLocalCalendar: () => parseLocalCalendar,
	parseOffsetInstant: () => parseOffsetInstant,
	resolveLocalInstant: () => resolveLocalInstant
});
/**
* Validate and canonicalize one caller-supplied IANA zone at a wire boundary.
*
* The canonical name is what a later reader needs: a zone identity is stored on
* durable records and resolved again by another process, so an alias accepted
* here would not compare equal to the zone a reader derives.
* @param value - the caller's reported zone name.
* @returns the canonical zone, or `undefined` when the name is unusable.
*/
function canonicalClientTimeZone(value) {
	const resolved = canonicalizeTimeZone(value);
	return resolved.kind === "accepted" ? resolved.timeZone : void 0;
}
// ../dsh-rust-port-checks/ui1-tmp/build-check/entry.js
console.log(Object.keys(util_time_exports).length, typeof RRule);

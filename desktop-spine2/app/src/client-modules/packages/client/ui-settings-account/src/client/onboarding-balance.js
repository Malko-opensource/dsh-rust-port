import { Big } from 'big.js';
export function hasOnboardingCredit(balance) {
    return balance?.status === 'ready' && [...balance.value, ...balance.bonusWallets].some(wallet => new Big(wallet.balance).gt(0));
}

export class BrowserLogin {
    destination;
    popup = null;
    navigated = false;
    attempt;
    constructor(destination) {
        this.destination = destination;
    }
    async start(request, latest) {
        this.begin();
        try {
            this.follow(await request());
            this.update(latest());
        }
        catch (error) {
            this.dispose();
            throw error;
        }
    }
    begin() {
        this.dispose();
        this.popup = window.open('about:blank', '_blank');
        if (this.popup)
            this.popup.opener = null;
    }
    follow(view) {
        this.attempt = view.attempt?.id;
        this.update(view);
    }
    update(view) {
        const attempt = view?.attempt;
        if (attempt?.id !== this.attempt)
            return;
        if (attempt && ['failed', 'expired', 'cancelled'].includes(attempt.phase)) {
            this.dispose();
            return;
        }
        if (attempt?.phase === 'succeeded') {
            if (!this.navigated)
                this.popup?.close();
            this.popup = null;
            this.attempt = undefined;
            return;
        }
        if (!attempt?.authorizeUrl || this.navigated)
            return;
        this.navigated = true;
        if (this.popup && !this.popup.closed)
            this.popup.location.replace(this.destination(attempt.authorizeUrl));
    }
    dispose() {
        this.popup?.close();
        this.popup = null;
        this.attempt = undefined;
        this.navigated = false;
    }
}

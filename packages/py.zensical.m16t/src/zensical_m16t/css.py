from __future__ import annotations

CSS = """
.m16t-document-metadata {
  display: flex;
  flex-wrap: wrap;
  gap: 0.3rem;
  margin: 0 0 1rem;
}

.m16t-document-metadata__item {
  display: inline-flex;
  align-items: stretch;
  overflow: hidden;
  border: 0.05rem solid var(--md-default-fg-color--lightest);
  border-radius: 0.3rem;
  box-shadow: var(--md-shadow-z1);
}

.m16t-document-metadata__label,
.m16t-document-metadata__value {
  display: inline-flex;
  align-items: center;
  min-height: 1.3rem;
  padding: 0.12rem 0.4rem;
  font-size: 50%;
  line-height: 1.2;
}

.m16t-document-metadata__label {
  color: var(--md-default-bg-color);
  background: var(--md-primary-fg-color);
  font-weight: 700;
  letter-spacing: 0.02em;
  text-transform: uppercase;
}

.m16t-document-metadata__value {
  color: var(--md-default-fg-color);
  background: var(--md-code-bg-color);
  font-family: inherit;
}

.ref-code.ref-code--rt,
.ref-code.ref-code--dt {
  display: inline-block;
  min-width: 1.4em;
  margin-inline-end: 0.3em;
  text-align: center;
  font-weight: 700;
  background: var(--md-code-bg-color, transparent);
}

.ref-code.ref-code--rt {
  color: var(--md-code-fg-color, currentColor);
  color: color-mix(in srgb, var(--md-primary-fg-color, currentColor) 35%, var(--md-code-fg-color, currentColor));
}

.ref-code.ref-code--dt {
  color: var(--md-code-fg-color, currentColor);
  color: color-mix(in srgb, var(--md-accent-fg-color, currentColor) 35%, var(--md-code-fg-color, currentColor));
}
""".strip()

LAST := $(shell ls -d src/bin/day[0-9][0-9] 2>/dev/null | tail -n1 | tr -dc 0-9)
DAY ?= $(shell expr "$(or $(LAST),0)" + 1)

.PHONY: day
day:
	@dir=src/bin/$$(printf 'day%02d' $$(expr "$(DAY)" + 0)); \
	if [ -e "$$dir" ]; then echo "$$dir already exists" >&2; exit 1; fi; \
	cp -r template "$$dir"; \
	echo "created $$dir"

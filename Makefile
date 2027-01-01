.PHONY: try csql docker-down

# The disposable database of scripts/cubrid-up.sh. CUBRID_TEST_PORT chooses the port.
CUBRID_TEST_PORT ?= 33000
COOKBOOK_PORT ?= $(CUBRID_TEST_PORT)
COOKBOOK_CONTAINER ?= cubrid-cookbook
COOKBOOK_DB ?= cookbook
COOKBOOK_USER ?= cookbook
COOKBOOK_PASSWORD ?= cookbook-local-only
export COOKBOOK_PORT COOKBOOK_CONTAINER COOKBOOK_DB COOKBOOK_USER COOKBOOK_PASSWORD
CSQL_ARGS = csql -u "$$COOKBOOK_USER" -p "$$COOKBOOK_PASSWORD" "$$COOKBOOK_DB"
CSQL = docker exec --user cubrid "$$COOKBOOK_CONTAINER" $(CSQL_ARGS)
# Pass SQL on as typed: without $(value) and unexport, Make would expand "$(...)" in the
# statement and could run it as a command on this machine.
export LAB_SQL = $(value SQL)
unexport SQL

# Only a container that cubrid-up.sh created is started again; for any other one of the
# same name, cubrid-up.sh stops with an explanation.
try: ## Start CUBRID in Docker, wait until it answers and run a first query
	@if [ "$$(docker container inspect -f '{{index .Config.Labels "cookbook.managed"}}' "$$COOKBOOK_CONTAINER" 2>/dev/null)" = true ]; then \
		port="$$(docker container inspect -f '{{with index .HostConfig.PortBindings "33000/tcp"}}{{(index . 0).HostPort}}{{end}}' "$$COOKBOOK_CONTAINER")"; \
		if [ "$$port" != "$$COOKBOOK_PORT" ]; then \
			echo "'$$COOKBOOK_CONTAINER' was created for port $$port. Use CUBRID_TEST_PORT=$$port," >&2; \
			echo "or delete it and its data with scripts/cubrid-down.sh and run make try again." >&2; \
			exit 1; \
		fi; \
		docker start "$$COOKBOOK_CONTAINER" >/dev/null; \
	else scripts/cubrid-up.sh; fi
	@scripts/cubrid-wait.sh
	@$(CSQL) -c "SELECT VERSION()"

csql: ## Open CUBRID's own SQL shell, or run one statement with SQL="..."
ifdef SQL
	@$(CSQL) -c "$$LAB_SQL"
else
	@docker exec -it --user cubrid "$$COOKBOOK_CONTAINER" $(CSQL_ARGS)
endif

docker-down: ## Stop CUBRID and keep the data (scripts/cubrid-down.sh deletes it)
	@if [ "$$(docker container inspect -f '{{index .Config.Labels "cookbook.managed"}}' "$$COOKBOOK_CONTAINER" 2>/dev/null)" != true ]; then \
		echo "scripts/cubrid-up.sh did not create a container named '$$COOKBOOK_CONTAINER'; nothing stopped" >&2; exit 1; \
	fi
	docker stop "$$COOKBOOK_CONTAINER"

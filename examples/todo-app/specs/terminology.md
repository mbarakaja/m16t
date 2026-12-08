# Terminology

Shared concepts for the Todo App live here and in their owning PRDs.

## :td:todo.platform.account Account

An Account is a registered user identity that owns one or more
:tr:todo.tasks.list collections and is subscribed to a :tr:todo.platform.plan.

### Isolation

All lists and tasks belong to a single Account unless explicitly shared.

## :td:todo.platform.plan Subscription plan

A Subscription plan (`free` or `pro`) defines the storage, list-count, and
sync-history limits applied to an :tr:todo.platform.account.

## :td:todo.tasks.item Task item

A Task item is a single unit of work with a title, completion state, and
optional due date inside a :tr:todo.tasks.list.

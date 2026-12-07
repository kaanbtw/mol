#include "ft_list.h"
#include <stdio.h>
#include <stdlib.h>
__attribute__((unused)) static t_list *mk(void *d, t_list *n){ t_list *p = malloc(sizeof(*p)); p->data = d; p->next = n; return p; }
__attribute__((unused)) static void fr(t_list *h){ while (h) { t_list *n = h->next; free(h); h = n; } }

void ft_sorted_list_merge(t_list **a, t_list *b, int (*cmp)());
static t_list *node(void *d, t_list *n){ t_list *p = malloc(sizeof(*p)); p->data = d; p->next = n; return p; }
static int cmp(void *a, void *b){ return ((char *)a)[0] - ((char *)b)[0]; }
static void show(t_list *h){ while (h){ printf("%s", (char *)h->data); h = h->next; if (h) printf(" "); } printf("\n"); }
int main(void){
    t_list *a = 0;
    t_list *b = node("c", node("a", 0));
    ft_sorted_list_merge(&a, b, cmp);
    show(a);
    fr(a);
    a = node("b", 0);
    ft_sorted_list_merge(&a, 0, cmp);
    printf("%s %d\n", (char *)a->data, a->next == 0);
    fr(a);
    a = node("a", node("c", 0));
    b = node("b", node("b", 0));
    ft_sorted_list_merge(&a, b, cmp);
    show(a);
    fr(a);
    return 0;
}
